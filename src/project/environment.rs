//! What a result depends on besides the code: the compiler and the build
//! settings. When one of them changes, no earlier result counts.

use std::collections::BTreeMap;
use std::env;
use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;

use anyhow::{Context, Result, ensure};
use ignore::WalkBuilder;
use serde::{Deserialize, Serialize};

use super::files::is_generated;
use super::manifest::build_settings;
use super::{Workspace, relative};
use crate::fingerprint::{Digest, Hasher};

/// Raise it when the meaning of a fingerprint or of a record changes. Every
/// project then runs all of its tests once.
const RULES: &str = "4";

/// The environment variables that change how Cargo compiles.
const BUILD_VARIABLES: [&str; 5] = [
  "RUSTFLAGS",
  "CARGO_ENCODED_RUSTFLAGS",
  "RUSTC",
  "CC",
  "CFLAGS",
];

/// The compiler and the build settings, by a name that a person knows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Environment(BTreeMap<String, String>);

impl Environment {
  /// Reads the environment of a workspace.
  ///
  /// # Errors
  ///
  /// Returns an error when the compiler or a manifest cannot be read.
  pub fn read(workspace: &Workspace) -> Result<Self> {
    let mut parts = BTreeMap::new();
    parts.insert("the rules of cargo-dissect".to_owned(), RULES.to_owned());
    parts.insert("the Rust compiler".to_owned(), compiler()?);
    parts.insert("the build variables".to_owned(), variables());

    for path in workspace.manifests() {
      let name = relative(&workspace.root, &path);
      let settings = std::fs::read_to_string(&path)
        .map_err(Into::into)
        .and_then(|text| build_settings(&text))
        .with_context(|| format!("cannot read {}", path.display()))?;
      parts.insert(name, Digest::of(settings).to_string());
    }

    Ok(Self(parts))
  }

  /// An environment with only a compiler.
  #[cfg(test)]
  pub fn with_compiler(version: &str) -> Self {
    let part = ("the Rust compiler".to_owned(), version.to_owned());
    Self(BTreeMap::from([part]))
  }

  /// The names of the parts that differ.
  pub fn changes<'a>(&'a self, other: &'a Self) -> Vec<&'a str> {
    let names = self.0.keys().chain(other.0.keys());
    let mut changed: Vec<_> = names
      .filter(|name| self.0.get(*name) != other.0.get(*name))
      .map(String::as_str)
      .collect();

    changed.sort_unstable();
    changed.dedup();
    changed
  }

  /// One digest for all parts.
  pub fn digest(&self) -> Digest {
    let mut hasher = Hasher::default();

    for (name, value) in &self.0 {
      hasher.field(name);
      hasher.field(value);
    }

    hasher.finish()
  }
}

/// The name of the host platform, such as `x86_64-unknown-linux-gnu`.
///
/// # Errors
///
/// Returns an error when the compiler does not name its host.
pub(crate) fn host() -> Result<String> {
  let version = compiler()?;
  let host = version.lines().find_map(|line| line.strip_prefix("host: "));
  host
    .map(str::to_owned)
    .context("rustc does not name its host platform")
}

/// What the compiler says about itself. One process asks only once.
fn compiler() -> Result<String> {
  static ANSWER: OnceLock<String> = OnceLock::new();

  if let Some(answer) = ANSWER.get() {
    return Ok(answer.clone());
  }

  let answer = ask_compiler()?;
  Ok(ANSWER.get_or_init(|| answer).clone())
}

fn ask_compiler() -> Result<String> {
  let rustc = env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
  let output = Command::new(rustc)
    .arg("-vV")
    .output()
    .context("cannot start rustc")?;

  ensure!(output.status.success(), "`rustc -vV` failed");
  Ok(String::from_utf8(output.stdout)?)
}

fn variables() -> String {
  let mut found: Vec<_> = env::vars()
    .filter(|(name, _)| {
      let profile = name.starts_with("CARGO_PROFILE_");
      // The number of jobs changes the speed, not the result.
      let build =
        name.starts_with("CARGO_BUILD_") && name != "CARGO_BUILD_JOBS";
      profile || build || BUILD_VARIABLES.contains(&name.as_str())
    })
    .map(|(name, value)| format!("{name}={value}"))
    .collect();

  found.sort_unstable();
  found.join("\n")
}

fn file_digest(path: &Path) -> Result<Digest> {
  let bytes = std::fs::read(path)
    .with_context(|| format!("cannot read {}", path.display()))?;
  Ok(Digest::of(bytes))
}

/// The digest of all files in the folder of a package.
pub(super) fn folder_digest(folder: &Path) -> Result<Digest> {
  let mut hasher = Hasher::default();
  let walk = WalkBuilder::new(folder)
    .filter_entry(|entry| !is_generated(entry))
    .sort_by_file_path(Ord::cmp)
    .build();

  for entry in walk {
    let entry = entry?;

    if entry.file_type().is_some_and(|kind| kind.is_file()) {
      hasher.field(relative(folder, entry.path()));
      hasher.field(file_digest(entry.path())?);
    }
  }

  Ok(hasher.finish())
}

#[cfg(test)]
#[path = "tests/environment.rs"]
mod tests;
