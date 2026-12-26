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
    if let Some(folder) = &common.records {
      mark_generated(folder)?;
    }

    Ok(Self {
      record: read_record(&record_file)?,
      environment: time(Phase::Environment, || Environment::read(&workspace))?,
      dependencies: time(Phase::Dependencies, || {
        Dependencies::read(&workspace)
      })?,
      files: time(Phase::ProjectFiles, || {
        Files::read(&workspace, &record_file)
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
    self.record = read_record(&self.record_file)?;
    Ok(())
  }

  /// Whether every test passed on exactly this state of the project. Then no
  /// build is needed.
  pub fn is_settled(&self) -> bool {
    time(Phase::Changes, || self.has_settled_state())
  }

  fn has_settled_state(&self) -> bool {
    let settings = &self.workspace.settings;
    let sources = self.known_sources();
    let is_compiled = |path: &str| self.record.compiled.contains(path);
    let files = self.files.relevant(settings, &self.record.sources);
    let files = files.of_build(settings, &sources, is_compiled);
    self.record.settled == Some(self.digest(&files))
  }

  /// The source files that are known without a build.
  pub fn known_sources(&self) -> HashSet<String> {
    let mut sources = self.record.sources.clone();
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

    Ok(Forecast::between(&self.record, &present))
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

    Ok(Analysis {
      project: self,
      build,
      tests,
      relevant,
      named,
    })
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

fn read_record(file: &Path) -> Result<Record> {
  time(Phase::Record, || Record::read(file))
}

/// The options name the file, or a folder with one file for each shard.
fn record_file(
  common: &Common,
  workspace: &Workspace,
  shard: Option<Shard>,
) -> PathBuf {
  let name = shard.map_or("all".to_owned(), Shard::file_name);
  let in_folder = common.records.as_ref().map(|folder| folder.join(name));
  let file = common.record_file.clone().or(in_folder);
  file.unwrap_or_else(|| workspace.record_file())
}
