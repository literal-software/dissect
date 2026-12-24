//! The steps that most commands share: read, build, list and select.

use std::path::PathBuf;

use anyhow::Result;

use super::arguments::Common;
use crate::compile::{Build, build};
use crate::execute::{Execution, Tests};
use crate::fingerprint::Digest;
use crate::plan::{Bundle, Chunk};
use crate::project::{Environment, Files, Runner, Workspace};
use crate::record::{Record, Snapshot, Trace};
use crate::report::Words;
use crate::select::Selection;

/// A project and its record, before a build.
pub struct Project {
  pub workspace: Workspace,
  pub record: Record,
  pub record_file: PathBuf,
  pub common: Common,
  environment: Environment,
  files: Files,
}

/// A project after a build, with the tests in it.
pub struct Analysis {
  pub project: Project,
  pub build: Build,
  pub tests: Tests,
  /// The files that can be the input of a test.
  relevant: Files,
}

impl Project {
  /// Reads the project of the current folder.
  pub fn open(common: &Common) -> Result<Self> {
    let workspace = Workspace::find(&common.build)?;
    let record_file = common
      .record_file
      .clone()
      .unwrap_or_else(|| workspace.record_file());

    Ok(Self {
      record: Record::read(&record_file)?,
      environment: Environment::read(&workspace)?,
      files: Files::read(&workspace, &record_file)?,
      record_file,
      common: common.clone(),
      workspace,
    })
  }

  /// Whether every test passed on exactly this state of the project. Then no
  /// build is needed.
  pub fn is_settled(&self) -> bool {
    let settings = &self.workspace.settings;
    let files = self.files.relevant(settings, &self.record.sources);
    self.record.settled == Some(self.digest(&files))
  }

  /// Builds the tests and lists them.
  pub fn analyze(self) -> Result<Analysis> {
    let build = build(&self.workspace, &self.environment, &self.common.build)?;
    let tests = self.execution(&[]).list(&build.programs)?;
    let settings = &self.workspace.settings;
    let relevant = self.files.relevant(settings, &build.sources);

    Ok(Analysis {
      project: self,
      build,
      tests,
      relevant,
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

  pub fn runner(&self) -> Runner {
    self.common.runner.unwrap_or(self.workspace.settings.runner)
  }

  /// Marks the state of a plan as settled when every test has passed on it.
  pub fn settle(&mut self, bundle: &Bundle) {
    let active = &bundle.active_tests;
    let selection = Selection::between(&self.record, bundle.snapshot(), active);

    if selection.selected().is_empty() {
      self.record.settled = Some(self.digest(&bundle.files));
    }
  }

  /// One digest for everything that the result of all tests depends on.
  fn digest(&self, files: &Files) -> Digest {
    let environment = self.environment.digest();
    let files = files.digest();
    let runner = self.runner();
    let ignored = self.common.include_ignored;
    Digest::of(format!("{environment} {files} {runner:?} {ignored}"))
  }
}

impl Analysis {
  /// The state of the project that the build belongs to.
  pub fn snapshot(&self) -> Snapshot<'_> {
    Snapshot {
      environment: &self.project.environment,
      index: &self.build.index,
      files: &self.relevant,
      sources: &self.build.sources,
      settings: &self.project.workspace.settings,
    }
  }

  /// Compares the build with the record.
  pub fn select(&self) -> Selection {
    let record = &self.project.record;
    Selection::between(record, self.snapshot(), &self.tests.active)
  }

  /// Describes the reasons of a selection.
  pub fn words(&self) -> Words<'_> {
    Words {
      record: &self.project.record,
      index: &self.build.index,
    }
  }

  /// Packs the state for other machines.
  pub fn into_bundle(self, chunks: Vec<Chunk>) -> Bundle {
    Bundle {
      options: self.project.common.build,
      environment: self.project.environment,
      index: self.build.index,
      files: self.relevant,
      sources: self.build.sources,
      settings: self.project.workspace.settings,
      all_tests: self.tests.all,
      active_tests: self.tests.active,
      include_ignored: self.project.common.include_ignored,
      chunks,
    }
  }

  /// Takes over the results of a run and writes the record.
  pub fn update(&mut self, traces: Vec<Trace>) -> Result<()> {
    let mut record = std::mem::take(&mut self.project.record);
    record.update(self.snapshot(), &self.tests.all, traces);
    self.project.record = record;

    if self.select().selected().is_empty() {
      self.project.record.settled = Some(self.project.digest(&self.relevant));
    }

    self.project.record.write(&self.project.record_file)
  }
}
