//! The state before a build: the project and its record.

use std::path::PathBuf;

use anyhow::Result;

use super::Analysis;
use crate::cli::arguments::Common;
use crate::compile::build;
use crate::execute::Execution;
use crate::fingerprint::Digest;
use crate::plan::Bundle;
use crate::project::{Dependencies, Environment, Files, Runner, Workspace};
use crate::record::Record;
use crate::select::Selection;

/// A project and its record, before a build.
pub(in crate::cli) struct Project {
  pub workspace: Workspace,
  pub record: Record,
  pub record_file: PathBuf,
  pub common: Common,
  pub(super) environment: Environment,
  dependencies: Dependencies,
  files: Files,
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
      dependencies: Dependencies::read(&workspace)?,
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
    let build = build(
      &self.workspace,
      &self.environment,
      &self.dependencies,
      &self.common.build,
    )?;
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

  /// The program that runs the tests. An option overrides the settings.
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
  pub(super) fn digest(&self, files: &Files) -> Digest {
    let environment = self.environment.digest();
    let dependencies = self.dependencies.digest();
    let files = files.digest();
    let runner = self.runner();
    let ignored = self.common.include_ignored;
    Digest::of(format!(
      "{environment} {dependencies} {files} {runner:?} {ignored}"
    ))
  }
}
