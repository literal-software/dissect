//! Runs in place of rustc for one workspace crate.

use std::env;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, ExitStatus};

use anyhow::{Context, Result};
use tempfile::TempPath;

use super::dependencies::sources;
use super::invocation::Invocation;
use crate::fingerprint::{Definition, Summary, ir};
use crate::storage;

/// The variable that tells this program to act as the wrapper. It names the
/// folder for the summaries.
pub const SUMMARY_FOLDER: &str = "CARGO_DISSECT_SUMMARIES";

/// The extension of a summary file.
pub const SUMMARY: &str = "summary";

/// Coverage needs one unit of IR for each crate. The line tables tell where a
/// function is.
const OPTIONS: [&str; 3] = [
  "-Cinstrument-coverage",
  "-Ccodegen-units=1",
  "-Cdebuginfo=line-tables-only",
];

/// The folder for the summaries, when Cargo started this program.
pub fn summary_folder() -> Option<PathBuf> {
  env::var_os(SUMMARY_FOLDER).map(PathBuf::from)
}

/// Compiles a crate and writes its summary. The first argument is the
/// compiler.
///
/// # Errors
///
/// Returns an error when the compiler cannot start or the summary cannot be
/// written.
pub fn run(arguments: &[OsString], folder: &Path) -> Result<ExitCode> {
  let (rustc, arguments) =
    arguments.split_first().context("Cargo gave no compiler")?;
  let mut command = Command::new(rustc);
  command.args(arguments);

  let Some(invocation) = Invocation::parse(arguments) else {
    return Ok(exit_code(command.status()?));
  };

  let ir = temporary_file(folder)?;

  if invocation.makes_test_code() {
    command.args(OPTIONS);
    command.arg(joined("--emit=llvm-ir=", &ir));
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
  let name = format!("{}.{SUMMARY}", invocation.unique_name());
  storage::write(&folder.join(name), &summary)?;

  Ok(ExitCode::SUCCESS)
}

/// The exit code of a finished program. A program that a signal stopped has
/// no code of its own.
pub fn exit_code(status: ExitStatus) -> ExitCode {
  let code = status.code().and_then(|code| u8::try_from(code).ok());
  code.map_or(ExitCode::FAILURE, ExitCode::from)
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
