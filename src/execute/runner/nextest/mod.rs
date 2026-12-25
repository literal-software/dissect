//! Runs the tests with cargo-nextest.

mod archive;
mod filter;
mod listing;

use std::collections::BTreeSet;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};

pub(crate) use archive::{archive, run_archive};

use super::{Execution, Finished, Tests};
use crate::compile::instrument;
use crate::execute::session::{Session, Task};
use crate::record::TestId;
use filter::expressions;
use listing::Listing;

/// Lists the tests of the build.
pub(super) fn list(execution: Execution<'_>) -> Result<Tests> {
  ensure_installed()?;

  let session = Session::start(&Task::List)?;
  let mut command = nextest("list");
  command
    .args(["--message-format", "json"])
    .args(execution.options.for_nextest())
    .args(&execution.workspace.targets)
    .args(ignored(execution))
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
  instrument(&mut command, execution.workspace)?;
  session.attach(&mut command)?;

  let output = command.output().context("cannot start cargo nextest")?;
  let errors = String::from_utf8_lossy(&output.stderr);
  ensure!(
    output.status.success(),
    "nextest cannot list the tests\n{errors}"
  );

  let listing: Listing = serde_json::from_slice(&output.stdout)
    .context("nextest gave an unknown list")?;
  Ok(listing.tests())
}

/// Builds nothing new and runs the selected tests.
pub(super) fn run(
  execution: Execution<'_>,
  selected: &BTreeSet<TestId>,
) -> Result<Finished> {
  let mut command = nextest("run");
  command
    .args(execution.options.for_nextest())
    .args(&execution.workspace.targets);
  instrument(&mut command, execution.workspace)?;
  finish(command, execution, selected)
}

/// Adds the selection to a `run` command and runs it.
fn finish(
  mut command: Command,
  execution: Execution<'_>,
  selected: &BTreeSet<TestId>,
) -> Result<Finished> {
  let session = Session::start(&Task::EachTest)?;

  // A list that names whole programs can match nothing on this machine.
  command.args(["--no-tests", "pass"]);

  // Select the tests.
  for expression in expressions(selected) {
    command.args(["-E", &expression]);
  }

  command.args(ignored(execution)).args(execution.arguments);
  session.attach(&mut command)?;

  Ok(Finished {
    status: command.status().context("cannot start cargo nextest")?,
    traces: session.traces()?,
  })
}

/// The options that add the tests with `#[ignore]`.
fn ignored(execution: Execution<'_>) -> &'static [&'static str] {
  if execution.include_ignored {
    &["--run-ignored", "all"]
  } else {
    &[]
  }
}

fn nextest(action: &str) -> Command {
  let mut command = Command::new("cargo");
  command.args(["nextest", action]);
  command
}

fn ensure_installed() -> Result<()> {
  let output = Command::new("cargo")
    .args(["nextest", "--version"])
    .output()
    .context("cannot start cargo")?;

  ensure!(
    output.status.success(),
    "cargo-nextest is not installed. Install it with \
     `cargo install --locked cargo-nextest`, or use \
     `--runner cargo-test`"
  );
  Ok(())
}
