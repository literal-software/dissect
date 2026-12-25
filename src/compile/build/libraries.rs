//! Compiles everything that the test programs share.
//!
//! These are the packages from outside the workspace, its own libraries and
//! its programs. They take most of the time of a build. One machine can
//! compile them for the others.

use std::fs::{self, File};
use std::io;

use anyhow::{Result, ensure};

use super::cargo::{Units, compile};
use super::prune::prune;
use super::reuse::{remember, restore_library_times};
use super::setup::prepare;
use crate::project::{BuildOptions, Dependencies, Environment, Workspace};

/// Compiles the libraries and the programs, but no test program.
///
/// It reuses an earlier build after a new checkout, and deletes the
/// dependencies that this build does not use.
///
/// # Errors
///
/// Returns an error when a library or a program does not compile.
pub(crate) fn build_libraries(
  workspace: &Workspace,
  environment: &Environment,
  dependencies: &Dependencies,
  options: &BuildOptions,
) -> Result<()> {
  restore_library_times(workspace)?;
  prepare(workspace, environment, dependencies)?;

  // Cargo reports each test program that the wrapper refuses as an error. So
  // its text is of use only when something else failed.
  let failure = workspace.failure_file();
  let text = workspace.data_folder().join("messages");

  if failure.exists() {
    fs::remove_file(&failure)?;
  }

  let output = remember(workspace, &workspace.library_contents_file(), || {
    let units = Units::Shared(File::create(&text)?);
    let output = compile(workspace, options, units)?;
    let is_built = !failure.exists() && !output.crates.is_empty();

    if !is_built {
      io::copy(&mut File::open(&text)?, &mut io::stderr())?;
    }

    ensure!(is_built, "the libraries do not compile");
    Ok(output)
  })?;

  prune(workspace, &output.crates)
}
