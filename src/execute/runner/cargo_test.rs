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

/// Two entries for each test program: one without the ignored tests and one
/// with them. A full run fills only the one that the options ask for, and
/// the other one stays in the record.
pub(super) fn list(programs: &[Program], with_ignored: bool) -> Tests {
  let entries = |with_ignored| {
    let ids = programs.iter().map(|it| it.id.as_str());
    ids.map(move |id| TestId::whole(id, with_ignored))
  };

  Tests {
    all: entries(false).chain(entries(true)).collect(),
    active: entries(with_ignored).collect(),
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
      let with_ignored = execution.include_ignored;
      let test = TestId::whole(&program.id, with_ignored);
      let task = ProgramTask {
        id: program.id.clone(),
        selected: selected.contains(&test),
        with_ignored,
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

#[cfg(test)]
#[path = "tests/cargo_test.rs"]
mod tests;
