//! Runs Cargo and collects what it made.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};
use cargo_metadata::{Artifact, CrateType, Message, PackageId};

use super::native::native_library;
use super::program::Program;
use super::prune::identities;
use super::setup::instrument;
use crate::compile::unit;
use crate::compile::wrapper::SHARED_ONLY;
use crate::fingerprint::Summary;
use crate::project::{BuildOptions, Workspace};

/// What Cargo made.
pub(super) struct Output {
  /// The test programs.
  pub programs: Vec<Program>,
  /// The libraries that build scripts compiled.
  pub native_code: Summary,
  /// The names of the workspace crates, test programs among them.
  pub units: HashSet<String>,
  /// The identities of the crates in this build.
  pub crates: HashSet<String>,
}

/// What Cargo has to compile.
pub(super) enum Units {
  /// The test programs, with all that they use.
  Tests,
  /// Only what the test programs use. The file gets the text of Cargo.
  Shared(File),
}

/// Compiles the tests, or only what they use.
///
/// Cargo has no option for the second case. So the wrapper refuses each test
/// program, and Cargo goes on with the rest. The caller has to look for other
/// errors.
pub(super) fn compile(
  workspace: &Workspace,
  options: &BuildOptions,
  units: Units,
) -> Result<Output> {
  let mut command = Command::new("cargo");
  command
    .args(match units {
      Units::Tests => ["test", "--no-run"].as_slice(),
      Units::Shared(_) => &["build", "--tests", "--keep-going"],
    })
    .arg("--message-format=json-render-diagnostics")
    .args(options.for_cargo())
    .args(&workspace.targets)
    .stdout(Stdio::piped());
  instrument(&mut command, workspace)?;

  let is_complete = matches!(units, Units::Tests);

  if let Units::Shared(text) = units {
    command.stderr(text);
    command.env(SHARED_ONLY, workspace.failure_file());
  }

  let mut cargo = command.spawn().context("cannot start cargo")?;
  let stdout = cargo.stdout.take().context("cargo has no output")?;
  let output = read_messages(workspace, BufReader::new(stdout));

  let is_built = cargo.wait()?.success() || !is_complete;
  ensure!(is_built, "the tests do not compile");
  output
}

fn read_messages(workspace: &Workspace, input: impl BufRead) -> Result<Output> {
  let members: HashMap<&PackageId, &str> = workspace
    .members()
    .into_iter()
    .map(|package| (&package.id, package.name.as_str()))
    .collect();
  let mut programs = Vec::new();
  let mut native_code = Vec::new();
  let mut units = HashSet::new();
  let mut crates = HashSet::new();

  for message in Message::parse_stream(input) {
    match message? {
      Message::CompilerArtifact(artifact) => {
        let paths = artifact.filenames.iter();
        crates.extend(paths.flat_map(|path| identities(path.as_str())));

        if let Some(package) = members.get(&artifact.package_id) {
          units.extend(units_of(&artifact, package));
          programs.extend(Program::from_artifact(&artifact, package));
        }
      }
      Message::BuildScriptExecuted(script) => {
        crates.extend(identities(script.out_dir.as_str()));

        if members.contains_key(&script.package_id) {
          native_code.extend(native_library(&script)?);
        }
      }
      _ => {}
    }
  }

  Ok(Output {
    programs,
    native_code: Summary::of(&native_code),
    units,
    crates,
  })
}

/// The names that the wrapper gives the unit of this artifact.
fn units_of(artifact: &Artifact, package: &str) -> Vec<String> {
  let target = &artifact.target;

  if artifact.profile.test {
    let path = artifact.executable.iter();
    let names = path.flat_map(|it| identities(it.as_str()));
    return names.map(|it| unit::test(&it)).collect();
  }

  let mut types = target.crate_types.iter();
  let is_program = types.any(|it| *it == CrateType::Bin);
  vec![unit::crate_of(package, &target.name, is_program)]
}
