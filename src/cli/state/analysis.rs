//! The state after a build: which tests exist and which are affected.

use anyhow::Result;

use super::Project;
use crate::compile::Build;
use crate::coverage::{Inputs, Untested};
use crate::execute::Tests;
use crate::fingerprint::Digest;
use crate::plan::{Bundle, Chunk};
use crate::project::{Files, Named, TestCode, relative};
use crate::record::{Snapshot, Trace};
use crate::report::Words;
use crate::select::{Selection, combine};
use crate::timings::{Phase, time};

/// A project after a build, with the tests in it.
pub(in crate::cli) struct Analysis {
  pub project: Project,
  pub build: Build,
  pub tests: Tests,
  /// The files that can be the input of a test.
  pub(super) relevant: Files,
  /// The paths that the source files name.
  pub(super) named: Named,
}

impl Analysis {
  /// The state of the project that the build belongs to.
  pub fn snapshot(&self) -> Snapshot<'_> {
    Snapshot {
      environment: &self.project.environment,
      index: &self.build.index,
      compile_millis: self.build.millis,
      files: &self.relevant,
      dependencies: self.project.dependencies.digest(),
      compiled: &self.build.compiled,
      sources: &self.build.sources,
      named: &self.named,
      settings: &self.project.workspace.settings,
    }
  }

  /// Joins the record with that of the other branch. The next run needs only
  /// the result.
  pub(super) fn combine_records(&mut self) {
    let record = std::mem::take(&mut self.project.record);
    let other = std::mem::take(&mut self.project.other);
    let tests = &self.tests.active;
    self.project.record = combine(record, other, self.snapshot(), tests);
  }

  /// Compares the build with the record.
  pub fn select(&self) -> Selection {
    let record = &self.project.record;
    time(Phase::Selection, || {
      Selection::between(record, self.snapshot(), &self.tests.active)
    })
  }

  /// Describes the reasons of a selection.
  pub fn words(&self) -> Words<'_> {
    Words {
      record: &self.project.record,
      index: &self.build.index,
    }
  }

  /// Finds the functions that no recorded test ran.
  pub fn untested(&self, limit: Option<&str>) -> Untested {
    let workspace = &self.project.workspace;
    let inputs = Inputs {
      record: &self.project.record,
      index: &self.build.index,
      tests: &self.tests,
      test_code: &TestCode::read(workspace, &self.build.sources),
      macro_crates: &workspace.macro_crates(),
      target_folder: &relative(&workspace.root, workspace.target_folder()),
    };
    Untested::find(inputs, limit)
  }

  /// Packs the state for other machines.
  pub fn into_bundle(self, chunks: Vec<Chunk>) -> Bundle {
    Bundle {
      state: self.state(),
      dependencies: self.project.dependencies.digest(),
      compiled: self.build.compiled,
      options: self.project.common.build,
      environment: self.project.environment,
      index: self.build.index,
      compile_millis: self.build.millis,
      files: self.relevant,
      sources: self.build.sources,
      named: self.named,
      settings: self.project.workspace.settings,
      all_tests: self.tests.all,
      active_tests: self.tests.active,
      include_ignored: self.project.common.include_ignored,
      chunks,
    }
  }

  /// One digest for everything that the results depend on.
  fn state(&self) -> Digest {
    let (sources, compiled) = (&self.build.sources, &self.build.compiled);
    let settings = &self.project.workspace.settings;
    let is_compiled = |path: &str| compiled.contains(path);
    let files = self.relevant.of_build(settings, sources, is_compiled);
    self.project.digest(&files)
  }

  /// Takes over the results of a run and writes the record.
  pub fn update(&mut self, traces: Vec<Trace>) -> Result<()> {
    let mut record = std::mem::take(&mut self.project.record);
    time(Phase::WriteRecord, || {
      record.update(self.snapshot(), &self.tests.all, traces);
    });
    self.project.record = record;

    if self.select().selected().is_empty() {
      self.project.record.settled = Some(self.state());
    }

    time(Phase::WriteRecord, || {
      self.project.record.write(&self.project.record_file)
    })
  }
}
