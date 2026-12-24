//! Runs in place of rustc for one workspace crate.

mod crate_id;
mod dependencies;
mod invocation;

use std::env;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use anyhow::{Context, Result};
use tempfile::TempPath;

use super::summaries;
use crate::fingerprint::{Definition, Summary, ir};
use crate::process::exit_code;
use crate_id::with_stable_id;
use dependencies::sources;
use invocation::Invocation;

/// The variable that tells this program to act as the wrapper. It names the
/// folder for the summaries.
pub(crate) const SUMMARY_FOLDER: &str = "CARGO_DISSECT_SUMMARIES";

/// Coverage needs one unit of IR for each crate. The line tables tell where a
/// function is.
const OPTIONS: [&str; 3] = [
  "-Cinstrument-coverage",
  "-Ccodegen-units=1",
  "-Cdebuginfo=line-tables-only",
];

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

  let ir = temporary_file(folder)?;

  if invocation.makes_test_code() {
    let package = env::var_os("CARGO_PKG_NAME").unwrap_or_default();
    command.args(with_stable_id(arguments, &package));
    command.args(OPTIONS);
    command.arg(joined("--emit=llvm-ir=", &ir));
  } else {
    command.args(arguments);
  }

  let status = command.status()?;

  if !status.success() {
    return Ok(exit_code(status));
  }

  // The file stays empty for a macro crate and a build script.
  let summary = Summary {
    definitions: definitions(&ir)?,
    sources: sources_of(&invocation)?,
  };
  summaries::write(folder, &invocation.unique_name(), &summary)?;

  Ok(ExitCode::SUCCESS)
}

fn definitions(ir: &Path) -> Result<Vec<Definition>> {
  let file = File::open(ir).context("rustc wrote no IR")?;
  ir::read(BufReader::new(file)).context("cannot read the IR")
}

/// A crate without a dependency file, such as a check, has no known sources.
fn sources_of(invocation: &Invocation) -> Result<Vec<String>> {
  let file = invocation.dependency_file();

  if !file.exists() {
    return Ok(Vec::new());
  }

  Ok(sources(&fs::read_to_string(file)?, &env::current_dir()?))
}

/// The IR of a large crate takes gigabytes, so the file is deleted as soon
/// as it is read.
fn temporary_file(folder: &Path) -> Result<TempPath> {
  fs::create_dir_all(folder)?;
  let file = tempfile::Builder::new().suffix(".ll").tempfile_in(folder)?;
  Ok(file.into_temp_path())
}

fn joined(option: &str, path: &Path) -> OsString {
  let mut argument = OsString::from(option);
  argument.push(path);
  argument
}
