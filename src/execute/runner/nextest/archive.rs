//! Moves compiled tests to other machines.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, absolute};

use anyhow::{Result, ensure};

use super::filter::programs;
use super::{ensure_installed, finish, nextest};
use crate::compile::instrument;
use crate::execute::runner::{Execution, Finished};
use crate::record::TestId;

/// Packs the programs with these tests into one file for other machines.
///
/// # Errors
///
/// Returns an error when nextest cannot write the archive.
pub(crate) fn archive(
  execution: Execution<'_>,
  file: &Path,
  selected: &BTreeSet<TestId>,
) -> Result<()> {
  let mut command = nextest("archive");
  command
    .arg("--archive-file")
    .arg(absolute(file)?)
    .args(execution.options.for_nextest())
    .args(&execution.workspace.targets)
    .args(programs(selected));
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
pub(crate) fn run_archive(
  execution: Execution<'_>,
  file: &Path,
  selected: &BTreeSet<TestId>,
) -> Result<Finished> {
  ensure_installed()?;
  fs::create_dir_all(execution.workspace.data_folder())?;

  let mut command = nextest("run");
  command
    .current_dir(&execution.workspace.root)
    .arg("--archive-file")
    .arg(absolute(file)?)
    .arg("--extract-to")
    .arg(execution.workspace.data_folder())
    .arg("--extract-overwrite")
    .arg("--workspace-remap")
    .arg(&execution.workspace.root);
  finish(command, execution, selected)
}
