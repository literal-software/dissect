//! Runs the tests with `cargo test`.
//!
//! `cargo test` runs the tests of a program together in one process, so a
//! recording covers the program as a whole. Doc tests are left out: their
//! code is compiled anew for each run, so nothing can be compared.

use std::collections::BTreeSet;
use std::process::Command;

use anyhow::{Context, Result};

use super::{Execution, Finished, Tests};
use crate::compile::{Program, instrument};
use crate::execute::session::{ProgramTask, Session, Task};
use crate::project::Workspace;
use crate::record::TestId;

/// One entry for each test program.
pub(super) fn list(programs: &[Program]) -> Tests {
  let all: BTreeSet<_> = programs
    .iter()
    .map(|program| TestId::whole(&program.id))
    .collect();
  Tests {
    active: all.clone(),
    all,
  }
}

/// The options that leave out the doc tests.
fn targets(workspace: &Workspace) -> Vec<String> {
  if workspace.targets.is_empty() {
    vec!["--tests".to_owned()]
  } else {
    workspace.targets.clone()
  }
}

/// Runs `cargo test`. The worker skips the programs that are not selected.
pub(super) fn run(
  execution: Execution<'_>,
  programs: &[Program],
  selected: &BTreeSet<TestId>,
) -> Result<Finished> {
  // Tell the worker which programs to run and which to skip.
  let tasks = programs
    .iter()
    .map(|program| {
      let selected = selected.contains(&TestId::whole(&program.id));
      let task = ProgramTask {
        id: program.id.clone(),
        selected,
      };
      (program.path.clone(), task)
    })
    .collect();
  let session = Session::start(&Task::WholePrograms(tasks))?;

  let mut command = Command::new("cargo");
  command
    .args(["test", "--no-fail-fast"])
    .args(targets(execution.workspace))
    .args(execution.options.for_cargo())
    .arg("--")
    .args(execution.arguments);

  if execution.include_ignored {
    command.arg("--include-ignored");
  }

  instrument(&mut command, execution.workspace)?;
  session.attach(&mut command)?;

  Ok(Finished {
    status: command.status().context("cannot start cargo test")?,
    traces: session.traces()?,
  })
}
