//! Runs one test program for Cargo or nextest and records it.

use std::collections::BTreeSet;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, ExitStatus};
use std::time::Instant;

use anyhow::{Context, Result};

use super::session::{SESSION_FOLDER, Task, WORKER, task};
use crate::compile::wrapper::{SUMMARY_FOLDER, exit_code};
use crate::profile::executed;
use crate::record::{TestId, Trace};

/// Where the profile runtime writes. The name of the process keeps programs
/// apart that the test starts itself.
const PROFILE_FILE: &str = "LLVM_PROFILE_FILE";

/// The variables of the instrumented build. A test that starts Cargo must
/// not inherit them.
const BUILD_VARIABLES: [&str; 5] = [
  SESSION_FOLDER,
  SUMMARY_FOLDER,
  "RUSTC_WORKSPACE_WRAPPER",
  "CARGO_INCREMENTAL",
  "CARGO_TARGET_DIR",
];

/// Whether these arguments ask this program to be the worker.
pub fn is_requested(arguments: &[OsString]) -> bool {
  arguments.first().is_some_and(|first| first == WORKER)
}

/// Runs a test program. The arguments are the marker of the worker, the
/// program and its own arguments.
///
/// # Errors
///
/// Returns an error when the program cannot start.
pub fn run(arguments: &[OsString]) -> Result<ExitCode> {
  let [_, program, rest @ ..] = arguments else {
    anyhow::bail!("the runner gave no test program");
  };
  let folder: PathBuf = env::var_os(SESSION_FOLDER)
    .context("there is no session")?
    .into();

  let mut command = Command::new(program);
  command.args(rest);

  for variable in BUILD_VARIABLES {
    command.env_remove(variable);
  }

  match purpose(&task(&folder)?, Path::new(program), rest) {
    Purpose::Record(test) => record(command, test, &folder),
    Purpose::Forward => forward(command),
    Purpose::Skip(program) => {
      println!("cargo-dissect: no change affects {program}");
      Ok(ExitCode::SUCCESS)
    }
  }
}

/// What to do with a program.
#[derive(Debug, PartialEq, Eq)]
enum Purpose {
  Record(TestId),
  Forward,
  Skip(String),
}

fn purpose(task: &Task, program: &Path, arguments: &[OsString]) -> Purpose {
  match task {
    Task::List => Purpose::Forward,
    Task::EachTest => {
      single_test(arguments).map_or(Purpose::Forward, Purpose::Record)
    }
    Task::WholePrograms(programs) => match programs.get(program) {
      Some(known) if known.selected => {
        Purpose::Record(TestId::whole(&known.id))
      }
      Some(known) => Purpose::Skip(known.id.clone()),
      None => Purpose::Forward,
    },
  }
}

/// The test that nextest asks for: `<program> --exact <name>`.
fn single_test(arguments: &[OsString]) -> Option<TestId> {
  let program = env::var("NEXTEST_BINARY_ID").ok()?;
  let name = exact_name(arguments)?;
  Some(TestId { program, name })
}

fn exact_name(arguments: &[OsString]) -> Option<String> {
  let texts: Vec<_> = arguments.iter().map(|it| it.to_string_lossy()).collect();

  if !texts.iter().any(|text| text == "--exact") {
    return None;
  }

  let name = texts.iter().find(|text| !text.starts_with("--"))?;
  Some(name.clone().into_owned())
}

/// Runs a program whose coverage has no use. The runtime would otherwise
/// leave a profile file in the folder of the project.
fn forward(mut command: Command) -> Result<ExitCode> {
  let folder = tempfile::tempdir()?;
  command.env(PROFILE_FILE, folder.path().join("%p.profraw"));
  Ok(exit_code(status_of(&mut command)?))
}

fn record(
  mut command: Command,
  test: TestId,
  session: &Path,
) -> Result<ExitCode> {
  let folder = tempfile::tempdir()?;
  command.env(PROFILE_FILE, folder.path().join("%p-%m.profraw"));

  let start = Instant::now();
  let status = status_of(&mut command)?;
  let millis = u32::try_from(start.elapsed().as_millis()).unwrap_or(u32::MAX);

  let functions = functions(folder.path()).unwrap_or_else(|error| {
    eprintln!("cargo-dissect: {test} has no record: {error:#}");
    None
  });

  // A test without a recording counts as failed, so it runs again.
  Trace {
    test,
    passed: status.success() && functions.is_some(),
    millis,
    functions: functions.unwrap_or_default().into_iter().collect(),
  }
  .write_into(session)?;

  Ok(exit_code(status))
}

fn status_of(command: &mut Command) -> Result<ExitStatus> {
  command.status().context("cannot start the test program")
}

/// The functions that the test ran, in all of its processes. A test that
/// ended without its exit handlers has no recording.
fn functions(folder: &Path) -> Result<Option<BTreeSet<u64>>> {
  let mut found = None;

  for entry in fs::read_dir(folder)? {
    let mut functions = executed(&fs::read(entry?.path())?)?;
    found
      .get_or_insert_with(BTreeSet::new)
      .append(&mut functions);
  }

  Ok(found)
}

#[cfg(test)]
#[path = "worker_tests.rs"]
mod tests;
