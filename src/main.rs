//! `cargo dissect`: runs only the tests that a change affects.
//!
//! Cargo also starts this program in place of rustc, and as the runner of
//! each test program. The environment and the arguments tell which part it
//! has.

use std::env;
use std::ffi::OsString;
use std::process::ExitCode;

use anyhow::Result;
use cargo_dissect::{cli, compile::wrapper, execute::worker};

fn main() -> ExitCode {
  start().unwrap_or_else(|error| {
    eprintln!("error: {error:#}");
    ExitCode::FAILURE
  })
}

fn start() -> Result<ExitCode> {
  let arguments: Vec<OsString> = env::args_os().skip(1).collect();

  if worker::is_requested(&arguments) {
    return worker::run(&arguments);
  }

  match wrapper::summary_folder() {
    Some(folder) => wrapper::run(&arguments, &folder),
    None => cli::run(),
  }
}
