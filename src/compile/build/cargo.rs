//! Runs Cargo and collects what it made.

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};
use cargo_metadata::{Message, PackageId};

use super::native::native_library;
use super::program::Program;
use super::prune::identities;
use super::setup::instrument;
use crate::fingerprint::Summary;
use crate::project::{BuildOptions, Workspace};

/// What Cargo made.
pub(super) struct Output {
  /// The test programs.
  pub programs: Vec<Program>,
  /// The libraries that build scripts compiled.
  pub native_code: Summary,
  /// The identities of the crates in this build.
  pub crates: HashSet<String>,
}

/// Compiles the tests.
pub(super) fn compile(
  workspace: &Workspace,
  options: &BuildOptions,
) -> Result<Output> {
  let mut command = Command::new("cargo");
  command
    .args([
      "test",
      "--no-run",
      "--message-format=json-render-diagnostics",
    ])
    .args(options.for_cargo())
    .args(&workspace.targets)
    .stdout(Stdio::piped());
  instrument(&mut command, workspace)?;

  let mut cargo = command.spawn().context("cannot start cargo")?;
  let stdout = cargo.stdout.take().context("cargo has no output")?;
  let output = read_messages(workspace, BufReader::new(stdout));

  ensure!(cargo.wait()?.success(), "the tests do not compile");
  output
}

fn read_messages(workspace: &Workspace, input: impl BufRead) -> Result<Output> {
  let members: HashMap<&PackageId, &str> = workspace
    .members()
    .into_iter()
    .map(|package| (&package.id, package.name.as_str()))
    .collect();
  let mut programs = Vec::new();
  let mut native_code = Summary::default();
  let mut crates = HashSet::new();

  for message in Message::parse_stream(input) {
    match message? {
      Message::CompilerArtifact(artifact) => {
        let paths = artifact.filenames.iter();
        crates.extend(paths.flat_map(|path| identities(path.as_str())));

        let package = members.get(&artifact.package_id);
        programs.extend(
          package.and_then(|name| Program::from_artifact(&artifact, name)),
        );
      }
      Message::BuildScriptExecuted(script) => {
        crates.extend(identities(script.out_dir.as_str()));

        if members.contains_key(&script.package_id) {
          native_code.definitions.extend(native_library(&script)?);
        }
      }
      _ => {}
    }
  }

  Ok(Output {
    programs,
    native_code,
    crates,
  })
}
