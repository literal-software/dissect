//! Runs one test program for Cargo or nextest and records it.

mod counters;
mod purpose;
mod recording;

use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, ExitStatus};

use anyhow::{Context, Result};

use super::session::{SESSION_FOLDER, WORKER, task};
use crate::compile::wrapper::SUMMARY_FOLDER;
use crate::process::exit_code;
use purpose::{Purpose, purpose};
use recording::record;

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
pub(crate) fn is_requested(arguments: &[OsString]) -> bool {
  arguments.first().is_some_and(|first| first == WORKER)
}

/// Runs a test program. The arguments are the marker of the worker, the
/// program and its own arguments.
///
/// # Errors
///
/// Returns an error when the program cannot start.
pub(crate) fn run(arguments: &[OsString]) -> Result<ExitCode> {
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

/// Runs a program whose coverage has no use. The runtime would otherwise
/// leave a profile file in the folder of the project.
fn forward(mut command: Command) -> Result<ExitCode> {
  let folder = tempfile::tempdir()?;
  command.env(PROFILE_FILE, folder.path().join("%p.profraw"));
  Ok(exit_code(status_of(&mut command)?))
}

fn status_of(command: &mut Command) -> Result<ExitStatus> {
  command.status().context("cannot start the test program")
}
