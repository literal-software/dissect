//! Compiles the packages from outside the workspace.
//!
//! They rarely change and take most of the time of a first build. One machine
//! can compile them for the others.

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};
use cargo_metadata::{Message, PackageId};

use super::setup::instrument;
use crate::compile::wrapper::REFUSE;
use crate::project::{BuildOptions, Workspace};

/// Compiles the packages and gives their number.
///
/// Cargo has no option for this. So the wrapper refuses each crate of the
/// workspace, and Cargo goes on with the rest. The error of a package that
/// does not compile comes up in the build of the tests.
///
/// # Errors
///
/// Returns an error when Cargo compiles none of the packages.
pub(crate) fn build_dependencies(
  workspace: &Workspace,
  options: &BuildOptions,
) -> Result<usize> {
  let mut command = Command::new("cargo");
  command
    .args(["build", "--tests", "--keep-going", "--message-format=json"])
    .args(options.for_cargo())
    .stdout(Stdio::piped())
    // Cargo reports each refused crate as an error.
    .stderr(Stdio::null());
  instrument(&mut command, workspace)?;
  command.env(REFUSE, "true");

  let mut cargo = command.spawn().context("cannot start cargo")?;
  let stdout = cargo.stdout.take().context("cargo has no output")?;
  let packages = compiled_packages(BufReader::new(stdout))?;
  cargo.wait()?;

  let is_expected = packages > 0 || workspace.dependencies().is_empty();
  ensure!(is_expected, "no dependency compiles");
  Ok(packages)
}

fn compiled_packages(input: impl BufRead) -> Result<usize> {
  let mut packages: Vec<PackageId> = Vec::new();

  for message in Message::parse_stream(input) {
    if let Message::CompilerArtifact(artifact) = message? {
      packages.push(artifact.package_id);
    }
  }

  packages.sort_unstable();
  packages.dedup();
  Ok(packages.len())
}
