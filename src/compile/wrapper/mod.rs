//! Runs in place of rustc for one workspace crate.

mod continuous;
mod crate_id;
mod dependencies;
mod invocation;
mod ir_files;

use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

use anyhow::{Context, Result};

use super::summaries::{self, WITHOUT_LINES};
use crate::fingerprint::Summary;
use crate::process::exit_code;
use crate_id::with_stable_id;
use dependencies::sources;
use invocation::Invocation;
use ir_files::IrFiles;

/// The variable that tells this program to act as the wrapper. It names the
/// folder for the summaries.
pub(crate) const SUMMARY_FOLDER: &str = "CARGO_DISSECT_SUMMARIES";

/// The variable that says whether the test programs keep the names of their
/// functions.
pub(crate) const FUNCTION_NAMES: &str = "CARGO_DISSECT_NAMES";

/// The variable that says whether a comment excludes code from the selection.
pub(crate) const HAS_MARKS: &str = "CARGO_DISSECT_MARKS";

/// The variable that makes the wrapper refuse each test program, so that Cargo
/// compiles only what they share. It names the file that shows another error.
pub(crate) const SHARED_ONLY: &str = "CARGO_DISSECT_SHARED_ONLY";

/// The folder for the summaries, when Cargo started this program.
pub(crate) fn summary_folder() -> Option<PathBuf> {
  env::var_os(SUMMARY_FOLDER).map(PathBuf::from)
}

/// Compiles a crate and writes its summary. The first argument is the
/// compiler.
///
/// # Errors
///
/// Returns an error when the compiler cannot start or the summary cannot be
/// written.
pub(crate) fn run(arguments: &[OsString], folder: &Path) -> Result<ExitCode> {
  let (rustc, arguments) =
    arguments.split_first().context("Cargo gave no compiler")?;
  let mut command = Command::new(rustc);

  let Some(invocation) = Invocation::parse(arguments) else {
    return Ok(exit_code(command.args(arguments).status()?));
  };

  let failure = env::var_os(SHARED_ONLY);

  if failure.is_some() && invocation.is_test_program() {
    return Ok(ExitCode::FAILURE);
  }

  let ir = IrFiles::new(&invocation)?;
  let package = env::var_os("CARGO_PKG_NAME").unwrap_or_default();
  let has_marks = env::var(HAS_MARKS).is_ok_and(|value| value == "true");

  if invocation.makes_test_code() {
    command.args(with_stable_id(arguments, &package));
    command.args(options(&invocation, has_marks));
  } else {
    command.args(arguments);
  }

  let start = Instant::now();
  let status = command.status()?;
  let millis = start.elapsed().as_millis();

  if !status.success() {
    if let Some(file) = failure {
      fs::write(file, "")?;
    }

    return Ok(exit_code(status));
  }

  if invocation.makes_test_code() && !has_lines(&invocation, has_marks) {
    fs::write(folder.join(WITHOUT_LINES), "")?;
  }

  // A macro crate and a build script have no IR.
  let summary = Summary {
    unit: invocation.unit(&package.to_string_lossy()),
    definitions: ir.definitions()?,
    sources: sources_of(&invocation)?,
    millis: u64::try_from(millis)?,
  };
  summaries::write(folder, &invocation.unique_name(), &summary)?;

  Ok(ExitCode::SUCCESS)
}

/// The options that make rustc count each function and write its IR.
fn options(invocation: &Invocation, has_marks: bool) -> Vec<&'static str> {
  let mut options = vec!["-Cinstrument-coverage", "--emit=llvm-ir"];
  options.extend(continuous::options());

  // LLVM compiles the units in parallel. An optimized build inlines code only
  // inside a unit, so several units would let one change move other code.
  options.push(if invocation.is_optimized() {
    "-Ccodegen-units=1"
  } else {
    "-Ccodegen-units=16"
  });

  // The names are about 40% of a test program, and only a backtrace needs them.
  if env::var(FUNCTION_NAMES).is_ok_and(|value| value == "false") {
    options.push("-Cstrip=symbols");
  }

  if has_lines(invocation, has_marks) {
    options.push("-Cdebuginfo=line-tables-only");
  }

  // Cargo sets this option only in a profile with debug information. The
  // default on Apple collects the line tables of each program in a folder.
  if cfg!(target_vendor = "apple")
    && !invocation.has_debug_information()
    && has_marks
  {
    options.push("-Csplit-debuginfo=off");
  }

  options
}

/// Whether the crate gets line tables, which tell where a function is. They
/// take time, so a profile without debug information gets them only for a
/// mark.
fn has_lines(invocation: &Invocation, has_marks: bool) -> bool {
  invocation.has_debug_information() || has_marks
}

/// A crate without a dependency file, such as a check, has no known sources.
fn sources_of(invocation: &Invocation) -> Result<Vec<String>> {
  let file = invocation.dependency_file();

  if !file.exists() {
    return Ok(Vec::new());
  }

  Ok(sources(&fs::read_to_string(file)?, &env::current_dir()?))
}

#[cfg(test)]
#[path = "tests/options.rs"]
mod tests;
