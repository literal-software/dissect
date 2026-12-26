//! The state before a build: the project and its record.

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use anyhow::Result;

use super::Analysis;
use crate::cli::arguments::Common;
use crate::compile::summaries::FORMAT;
use crate::compile::{Build, build, build_libraries};
use crate::execute::Execution;
use crate::fingerprint::Digest;
use crate::forecast::{Forecast, Present, readers};
use crate::project::{
  Dependencies, Environment, Files, Named, Readable, Runner, Shard, Workspace,
  add_declared, mark_generated,
};
use crate::record::{Record, TestId};
use crate::timings::{Phase, time};

/// A project and its record, before a build.
pub(in crate::cli) struct Project {
  pub workspace: Workspace,
  pub record: Record,
  /// The record of another branch. Without one, it is empty.
  pub(super) other: Record,
  pub record_file: PathBuf,
  pub common: Common,
  pub(super) environment: Environment,
  pub(super) dependencies: Dependencies,
  files: Files,
}

impl Project {
  /// Reads the project of the current folder.
  pub fn open(common: &Common) -> Result<Self> {
    let find = || Workspace::find(&common.build);
    let workspace = time(Phase::Workspace, find)?;
    let record_file = record_file(common, &workspace, common.build.shard);

    // The records are no files of the project.
    for folder in common.records.iter().chain(&common.other_records) {
      mark_generated(folder)?;
    }

    let record_files = [&record_file].into_iter();
    let record_files = record_files.chain(&common.other_record_file);
    let shard = common.build.shard;
    let (record, other) = read_records(common, &record_file, shard)?;

    Ok(Self {
      record,
      other,
      environment: time(Phase::Environment, || Environment::read(&workspace))?,
      dependencies: time(Phase::Dependencies, || {
        Dependencies::read(&workspace)
      })?,
      files: time(Phase::ProjectFiles, || {
        Files::read(&workspace, record_files)
      })?,
      record_file,
      common: common.clone(),
      workspace,
    })
  }

  /// Goes on with the programs and the record of one shard.
  pub fn take(&mut self, shard: Shard) -> Result<()> {
    self.workspace.take(shard, &self.common.build)?;
    self.record_file = record_file(&self.common, &self.workspace, Some(shard));
    (self.record, self.other) =
      read_records(&self.common, &self.record_file, Some(shard))?;
    Ok(())
  }

  /// Writes the record that a run without a build found. It can come from the
  /// other branch.
  pub fn keep_record(&self) -> Result<()> {
    let options = &self.common;

    if options.other_records.is_none() && options.other_record_file.is_none() {
      return Ok(());
    }

    self.record.write(&self.record_file)
  }

  /// Whether every test passed on exactly this state of the project. Then no
  /// build is needed. The record is then the one that shows it.
  pub fn is_settled(&mut self) -> bool {
    time(Phase::Changes, || self.has_settled_state())
  }

  fn has_settled_state(&mut self) -> bool {
    if self.settles(&self.record) {
      return true;
    }

    // The other record cannot replace a failure.
    let is_settled = !self.record.has_failure() && self.settles(&self.other);

    if is_settled {
      std::mem::swap(&mut self.record, &mut self.other);
    }

    is_settled
  }

  fn settles(&self, record: &Record) -> bool {
    let settings = &self.workspace.settings;
    let sources = self.sources_of(record);
    let is_compiled = |path: &str| record.compiled.contains(path);
    let files = self.files.relevant(settings, &record.sources);
    let files = files.of_build(settings, &sources, is_compiled);
    record.settled == Some(self.digest(&files))
  }

  /// The source files that are known without a build.
  pub fn known_sources(&self) -> HashSet<String> {
    self.sources_of(&self.record)
  }

  fn sources_of(&self, record: &Record) -> HashSet<String> {
    let mut sources = record.sources.clone();
    sources.extend(self.workspace.targets());
    add_declared(&mut sources, &self.workspace.root);
    sources
  }

  /// Estimates what a run has to do, without a build.
  pub fn forecast(&self) -> Result<Forecast> {
    time(Phase::Estimate, || self.estimate())
  }

  fn estimate(&self) -> Result<Forecast> {
    let settings = &self.workspace.settings;
    let sources = self.known_sources();
    let files = self.files.relevant(settings, &sources);
    let named = Named::read(&self.workspace, &sources)?;
    let present = Present {
      environment: &self.environment,
      dependencies: self.dependencies.digest(),
      files: &files,
      readable: Readable::new(&files, settings, &sources, &named),
      crates: &self.workspace.crates(),
    };

    Ok(Forecast::between(&self.record, &self.other, &present))
  }

  /// The tests that a change to the file affects, without a build. A file
  /// that is in no entry of the record gives `None`.
  pub fn readers(&self, path: &str) -> Result<Option<BTreeSet<&TestId>>> {
    let mut passed = self.record.passed();

    if !passed.any(|(_, passed)| passed.files.contains(path)) {
      return Ok(None);
    }

    let settings = &self.workspace.settings;
    let sources = self.known_sources();
    let named = Named::read(&self.workspace, &sources)?;
    let readable = Readable::new(&self.files, settings, &sources, &named);
    let crates = self.workspace.crates();
    Ok(Some(readers(&self.record, &readable, &crates, path)))
  }

  /// The name of the build of all that the test programs share: the folder of
  /// the build, the packages from outside the workspace, its own files and
  /// whether it has marks.
  pub fn libraries_name(&self) -> String {
    let environment = self.environment.digest();
    let dependencies = self.dependencies.digest();
    let has_marks = self.workspace.has_marks();
    let outside =
      Digest::of(format!("{environment} {dependencies} {FORMAT} {has_marks}"));
    let folder = self.workspace.data_folder_name();

    let settings = &self.workspace.settings;
    let files = self.files.relevant(settings, &self.known_sources());
    let files = files.only(|path| !self.workspace.is_beside_library(path));
    format!("{folder}-{}-{}", outside.short(), files.digest().short())
  }

  /// Builds all that the test programs share.
  pub fn compile_libraries(&self) -> Result<()> {
    build_libraries(
      &self.workspace,
      &self.environment,
      &self.dependencies,
      &self.common.build,
    )
  }

  /// Builds the tests.
  pub fn compile(&self) -> Result<Build> {
    build(
      &self.workspace,
      &self.environment,
      &self.dependencies,
      &self.common.build,
    )
  }

  /// Builds the tests and lists them.
  pub fn analyze(self) -> Result<Analysis> {
    let build = self.compile()?;
    let list = || self.execution(&[]).list(&build.programs);
    let tests = time(Phase::List, list)?;
    let settings = &self.workspace.settings;
    let relevant = self.files.relevant(settings, &build.sources);
    let named = time(Phase::NamedFiles, || {
      Named::read(&self.workspace, &build.sources)
    })?;

    let mut analysis = Analysis {
      project: self,
      build,
      tests,
      relevant,
      named,
    };
    analysis.combine_records();
    Ok(analysis)
  }

  /// How the tests run.
  pub fn execution<'a>(&'a self, arguments: &'a [String]) -> Execution<'a> {
    Execution {
      workspace: &self.workspace,
      options: &self.common.build,
      runner: self.runner(),
      include_ignored: self.common.include_ignored,
      arguments,
    }
  }

  /// The program that runs the tests. An option overrides the settings.
  pub fn runner(&self) -> Runner {
    self.common.runner.unwrap_or(self.workspace.settings.runner)
  }

  /// One digest for everything that the result of all tests depends on.
  pub(super) fn digest(&self, files: &Files) -> Digest {
    let environment = self.environment.digest();
    let dependencies = self.dependencies.digest();
    let files = files.digest();
    let runner = self.runner();
    let ignored = self.common.include_ignored;
    let contents = self.workspace.contents();
    let scope = self.common.build.scope();
    Digest::of(format!(
      "{environment} {dependencies} {files} {runner:?} {ignored} \
       {contents:?} {scope:?}"
    ))
  }
}

/// Reads the record and that of the other branch, if the options name one. An
/// empty record gives way to the other one.
fn read_records(
  common: &Common,
  file: &Path,
  shard: Option<Shard>,
) -> Result<(Record, Record)> {
  let record = read_record(file)?;
  let folder = common.other_records.as_ref();
  let in_folder = folder.map(|folder| folder.join(file_name(shard)));
  let other = match common.other_record_file.as_ref().or(in_folder.as_ref()) {
    Some(file) => read_record(file)?,
    None => Record::default(),
  };

  if record.is_empty() {
    Ok((other, record))
  } else {
    Ok((record, other))
  }
}

fn read_record(file: &Path) -> Result<Record> {
  time(Phase::Record, || Record::read(file))
}

/// The options name the file, or a folder with one file for each shard.
fn record_file(
  common: &Common,
  workspace: &Workspace,
  shard: Option<Shard>,
) -> PathBuf {
  let folder = common.records.as_ref();
  let in_folder = folder.map(|folder| folder.join(file_name(shard)));
  let file = common.record_file.clone().or(in_folder);
  file.unwrap_or_else(|| workspace.record_file())
}

/// The name of the record file of a shard.
fn file_name(shard: Option<Shard>) -> String {
  shard.map_or("all".to_owned(), Shard::file_name)
}
