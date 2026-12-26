//! The tests of a build, for either runner.

mod cargo_test;
mod libtest;
mod nextest;

use std::collections::BTreeSet;
use std::process::ExitStatus;

use anyhow::Result;

pub(crate) use nextest::{archive, run_archive};

use crate::compile::Program;
use crate::project::{BuildOptions, Runner, Workspace};
use crate::record::{TestId, Trace};

/// The tests of a project.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Tests {
  /// Every test, with the ignored ones.
  pub all: BTreeSet<TestId>,
  /// The tests that a full run would run.
  pub active: BTreeSet<TestId>,
}

/// How the tests run.
#[derive(Clone, Copy)]
pub(crate) struct Execution<'a> {
  /// The workspace of the tests.
  pub workspace: &'a Workspace,
  /// The options of the build.
  pub options: &'a BuildOptions,
  /// The program that runs the tests.
  pub runner: Runner,
  /// Whether tests with `#[ignore]` run too.
  pub include_ignored: bool,
  /// More arguments for the runner.
  pub arguments: &'a [String],
}

/// The end of a run.
pub(crate) struct Finished {
  /// The status of the runner.
  pub status: ExitStatus,
  /// What each test that ended left behind.
  pub traces: Vec<Trace>,
}

impl Execution<'_> {
  /// Lists the tests of a build.
  ///
  /// # Errors
  ///
  /// Returns an error when nextest is not installed or cannot list them.
  pub fn list(self, programs: &[Program]) -> Result<Tests> {
    match self.runner {
      Runner::Nextest => nextest::list(self),
      Runner::CargoTest => Ok(cargo_test::list(programs, self.include_ignored)),
    }
  }

  /// Whether a test program can pass although some of its tests did not run.
  /// Its result then says nothing about the whole program. nextest gives each
  /// test its own result, so a filter hides nothing there.
  pub fn can_hide_tests(self) -> bool {
    match self.runner {
      Runner::Nextest => false,
      Runner::CargoTest => libtest::can_leave_out_tests(self.arguments),
    }
  }

  /// Runs the selected tests.
  ///
  /// # Errors
  ///
  /// Returns an error when the runner cannot start. A test that
  /// fails gives a status and not an error.
  pub fn run(
    self,
    programs: &[Program],
    selected: &BTreeSet<TestId>,
  ) -> Result<Finished> {
    match self.runner {
      Runner::Nextest => nextest::run(self, selected),
      Runner::CargoTest => cargo_test::run(self, programs, selected),
    }
  }
}
