//! The program `cargo-dissect`.

use std::env;
use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
  let arguments: Vec<OsString> = env::args_os().skip(1).collect();

  cargo_dissect::start(&arguments).unwrap_or_else(|error| {
    eprintln!("error: {error:#}");
    ExitCode::FAILURE
  })
}
