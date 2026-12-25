//! Runs only the tests that a change affects.
//!
//! The work goes through these modules, in this order:
//!
//! 1. `project` finds the workspace, its settings and its files.
//! 2. `compile` builds the tests with coverage and keeps a summary of the
//!    code of each crate.
//! 3. `fingerprint` gives each compiled function one digest.
//! 4. `select` compares these digests with the `record` of each test.
//! 5. `execute` runs the selected tests. `profile` reads which functions
//!    each of them ran, and the record takes that over.
//!
//! `plan` splits step 5 over several machines, and `forecast` estimates before
//! step 2 how many of them a change needs. `coverage` finds the functions of
//! step 3 that are in no record. `report` writes the results for people, and
//! `cli` joins everything into commands.
//!
//! Cargo also starts this program in place of rustc, and as the runner of
//! each test program. `start` finds out which part the program has.

mod cli;
mod compile;
mod coverage;
mod execute;
mod fingerprint;
mod forecast;
mod plan;
mod process;
mod profile;
mod project;
mod record;
mod report;
mod select;
mod storage;
mod timings;

use std::ffi::OsString;
use std::process::ExitCode;

use anyhow::Result;

use compile::wrapper;
use execute::worker;

/// Does the work that the arguments and the environment ask for.
///
/// # Errors
///
/// Returns an error when the work cannot be done. A test that fails gives an
/// exit code and not an error.
pub fn start(arguments: &[OsString]) -> Result<ExitCode> {
  if worker::is_requested(arguments) {
    return worker::run(arguments);
  }

  match wrapper::summary_folder() {
    Some(folder) => wrapper::run(arguments, &folder),
    None => cli::run(),
  }
}
