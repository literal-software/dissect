//! Runs Cargo and collects what it made.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::BufReader;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};
use cargo_metadata::{BuildScript, Message, PackageId};
use rayon::prelude::*;

use super::program::Program;
use super::setup::{instrument, prepare};
use super::wrapper::SUMMARY;
use crate::fingerprint::{Definition, Digest, Index, Role, Summary};
use crate::project::{BuildOptions, Environment, Workspace};
use crate::storage;

/// The test programs of the workspace and the functions in them.
pub struct Build {
  /// The test programs.
  pub programs: Vec<Program>,
  /// The compiled functions.
  pub index: Index,
  /// The source files of the workspace crates.
  pub sources: HashSet<String>,
}

/// Compiles the tests without running them.
///
/// # Errors
///
/// Returns an error when the build fails.
pub fn build(
  workspace: &Workspace,
  environment: &Environment,
  options: &BuildOptions,
) -> Result<Build> {
  prepare(workspace, environment)?;

  let output = compile(workspace, options)?;
  let mut summaries = summaries(&workspace.summary_folder())?;
  // The index needs only the definitions.
  let sources = summaries
    .iter_mut()
    .flat_map(|it| it.sources.drain(..))
    .collect();
  summaries.push(output.native_code);

  Ok(Build {
    programs: output.programs,
    index: Index::new(summaries),
    sources,
  })
}

struct Output {
  programs: Vec<Program>,
  native_code: Summary,
}

fn compile(workspace: &Workspace, options: &BuildOptions) -> Result<Output> {
  let mut command = Command::new("cargo");
  command
    .args([
      "test",
      "--no-run",
      "--message-format=json-render-diagnostics",
    ])
    .args(options.for_cargo())
    .stdout(Stdio::piped());
  instrument(&mut command, workspace)?;

  let mut cargo = command.spawn().context("cannot start cargo")?;
  let stdout = cargo.stdout.take().context("cargo has no output")?;
  let output = read_messages(workspace, BufReader::new(stdout));

  ensure!(cargo.wait()?.success(), "the tests do not compile");
  output
}

fn read_messages(
  workspace: &Workspace,
  input: impl std::io::BufRead,
) -> Result<Output> {
  let members: HashMap<&PackageId, &str> = workspace
    .members()
    .into_iter()
    .map(|package| (&package.id, package.name.as_str()))
    .collect();
  let mut programs = Vec::new();
  let mut native_code = Summary::default();

  for message in Message::parse_stream(input) {
    match message? {
      Message::CompilerArtifact(artifact) => {
        let package = members.get(&artifact.package_id);
        programs.extend(
          package.and_then(|name| Program::from_artifact(&artifact, name)),
        );
      }
      Message::BuildScriptExecuted(script)
        if members.contains_key(&script.package_id) =>
      {
        native_code.definitions.extend(native_library(&script)?);
      }
      _ => {}
    }
  }

  Ok(Output {
    programs,
    native_code,
  })
}

/// The libraries that a build script compiled, for example from C. Nothing
/// records which test runs their code, so they count for every test.
fn native_library(script: &BuildScript) -> Result<Option<Definition>> {
  if script.linked_libs.is_empty() {
    return Ok(None);
  }

  let mut digests = Vec::new();

  for entry in fs::read_dir(&script.out_dir)? {
    let path = entry?.path();
    let extension = path.extension().and_then(|it| it.to_str());

    if matches!(extension, Some("a" | "so" | "dylib" | "lib" | "dll")) {
      digests.push(Digest::of(fs::read(path)?));
    }
  }

  Ok(Some(Definition {
    symbol: format!("native code of {}", script.package_id),
    digest: Digest::of_set(digests),
    references: Vec::new(),
    role: Role::Startup,
    source: None,
  }))
}

fn summaries(folder: &Path) -> Result<Vec<Summary>> {
  let entries: Result<Vec<_>, _> = fs::read_dir(folder)?.collect();

  entries?
    .into_par_iter()
    .map(|entry| entry.path())
    .filter(|path| path.extension().is_some_and(|it| it == SUMMARY))
    .map(|path| storage::read(&path))
    .collect()
}
