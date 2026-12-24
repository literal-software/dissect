//! Runs the tests with cargo-nextest.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::filter::expressions;
use super::runner::{Execution, Finished, Tests};
use super::session::{Session, Task};
use crate::compile::instrument;
use crate::record::TestId;

/// Lists the tests of the build.
pub fn list(execution: Execution<'_>) -> Result<Tests> {
  ensure_installed()?;

  let session = Session::start(&Task::List)?;
  let mut command = nextest("list");
  command
    .args(["--message-format", "json"])
    .args(execution.options.for_nextest())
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
  Ok(listing.tests(execution.include_ignored))
}

/// Builds nothing new and runs the selected tests.
pub fn run(
  execution: Execution<'_>,
  selected: &BTreeSet<TestId>,
) -> Result<Finished> {
  let mut command = nextest("run");
  command.args(execution.options.for_nextest());
  instrument(&mut command, execution.workspace)?;
  finish(command, execution, selected)
}

/// Packs the compiled tests into one file for other machines.
///
/// # Errors
///
/// Returns an error when nextest cannot write the archive.
pub fn archive(execution: Execution<'_>, file: &Path) -> Result<()> {
  let mut command = nextest("archive");
  command
    .arg("--archive-file")
    .arg(std::path::absolute(file)?)
    .args(execution.options.for_nextest());
  instrument(&mut command, execution.workspace)?;

  ensure!(command.status()?.success(), "nextest cannot pack the tests");
  Ok(())
}

/// Runs the selected tests of an archive.
///
/// The archive goes to the place where the tests were compiled. Some tests
/// contain paths from there, such as that of the program that they start.
///
/// # Errors
///
/// Returns an error when nextest cannot start.
pub fn run_archive(
  execution: Execution<'_>,
  file: &Path,
  selected: &BTreeSet<TestId>,
) -> Result<Finished> {
  ensure_installed()?;
  std::fs::create_dir_all(execution.workspace.data_folder())?;

  let mut command = nextest("run");
  command
    .current_dir(&execution.workspace.root)
    .arg("--archive-file")
    .arg(std::path::absolute(file)?)
    .arg("--extract-to")
    .arg(execution.workspace.data_folder())
    .arg("--extract-overwrite")
    .arg("--workspace-remap")
    .arg(&execution.workspace.root);
  finish(command, execution, selected)
}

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

  if execution.include_ignored {
    command.args(["--run-ignored", "all"]);
  }

  command.args(execution.arguments);
  session.attach(&mut command)?;

  Ok(Finished {
    status: command.status().context("cannot start cargo nextest")?,
    traces: session.traces()?,
  })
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

/// The part of nextest's list that matters here.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Listing {
  rust_suites: BTreeMap<String, Suite>,
}

#[derive(Deserialize)]
struct Suite {
  testcases: BTreeMap<String, TestCase>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct TestCase {
  ignored: bool,
  filter_match: FilterMatch,
}

#[derive(Deserialize)]
struct FilterMatch {
  status: String,
  reason: Option<String>,
}

impl Listing {
  fn tests(&self, include_ignored: bool) -> Tests {
    let mut tests = Tests::default();

    for (program, suite) in &self.rust_suites {
      for (name, case) in &suite.testcases {
        let test = TestId::new(program, name);

        if case.is_active(include_ignored) {
          tests.active.insert(test.clone());
        }

        tests.all.insert(test);
      }
    }

    tests
  }
}

impl TestCase {
  /// Whether nextest would run the test. The list has no option for ignored
  /// tests, so it reports them as filtered out for that reason.
  fn is_active(&self, include_ignored: bool) -> bool {
    let only_ignored = self.filter_match.reason.as_deref() == Some("ignored");
    let matches = self.filter_match.status == "matches" || only_ignored;
    matches && (include_ignored || !self.ignored)
  }
}

#[cfg(test)]
#[path = "nextest_tests.rs"]
mod tests;
