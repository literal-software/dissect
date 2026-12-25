//! The environment variables of an instrumented build.

use std::env;
use std::fs;
use std::process::Command;

use anyhow::{Context, Result, ensure};

use crate::compile::summaries::FORMAT;
use crate::compile::wrapper::{FUNCTION_NAMES, SUMMARY_FOLDER};
use crate::project::{Dependencies, Environment, Workspace};

/// Sets up a Cargo command so that it makes, or finds, the instrumented
/// build.
///
/// # Errors
///
/// Returns an error when the path of this program is unknown.
pub(crate) fn instrument(
  command: &mut Command,
  workspace: &Workspace,
) -> Result<()> {
  let program = env::current_exe().context("cannot find this program")?;
  let names = workspace.settings.function_names;

  command
    .current_dir(&workspace.root)
    .env("CARGO_TARGET_DIR", workspace.build_folder())
    .env("RUSTC_WORKSPACE_WRAPPER", program)
    .env(SUMMARY_FOLDER, workspace.summary_folder())
    // Incremental compilation splits a crate into many units of IR.
    .env("CARGO_INCREMENTAL", "0")
    .env(FUNCTION_NAMES, names.to_string());

  Ok(())
}

/// Removes the compiled workspace crates when Cargo gives the crates of this
/// build other file names. The summaries of the old ones would stay and
/// describe code that is no longer built.
///
/// # Errors
///
/// Returns an error when Cargo cannot clean the build.
pub(super) fn prepare(
  workspace: &Workspace,
  environment: &Environment,
  dependencies: &Dependencies,
) -> Result<()> {
  let marker = workspace.environment_file();

  // Cargo also puts the path of the compiler wrapper into the names.
  let program = env::current_exe().context("cannot find this program")?;
  let wanted = format!(
    "{} {} {} {} {FORMAT}",
    environment.digest(),
    dependencies.digest(),
    program.display(),
    workspace.settings.function_names
  );

  if fs::read_to_string(&marker).is_ok_and(|found| found == wanted) {
    return Ok(());
  }

  let summaries = workspace.summary_folder();

  // Cargo does not compile an unchanged crate again, so its summary would
  // stay missing.
  if workspace.build_folder().exists() {
    clean_members(workspace)?;
  }

  // Start again with an empty folder.
  if summaries.exists() {
    fs::remove_dir_all(&summaries)?;
  }

  fs::create_dir_all(&summaries)?;
  fs::write(marker, wanted).context("cannot write into the target folder")
}

fn clean_members(workspace: &Workspace) -> Result<()> {
  let mut command = Command::new("cargo");
  command.args(["clean", "--quiet"]);

  for package in workspace.members() {
    command.args(["--package", &package.name]);
  }

  instrument(&mut command, workspace)?;
  ensure!(command.status()?.success(), "`cargo clean` failed");
  Ok(())
}
