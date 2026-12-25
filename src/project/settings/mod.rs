//! The settings in `[workspace.metadata.dissect]`.

mod pattern;

use anyhow::{Context, Result};
use cargo_metadata::Metadata;
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub(crate) use pattern::Patterns;

/// The files that no test reads in a usual project. The macros of sqlx read
/// `.sqlx` while they are compiled, so a change shows in the compiled code.
const IGNORED: [&str; 8] = [
  "**/*.md",
  "**/LICENSE*",
  "**/.gitignore",
  "**/.gitattributes",
  "**/.editorconfig",
  ".github/**",
  ".vscode/**",
  "**/.sqlx/**",
];

/// The settings of a project.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Settings {
  /// The program that runs the tests.
  pub runner: Runner,
  /// The files that no test reads.
  pub ignore: Patterns,
  /// The files that any test can read, although no source file names them.
  /// They count when `ignore` names them too.
  pub watch: Patterns,
  /// The files that only some tests read.
  pub files: Vec<FileRule>,
  /// Groups of tests that must run on one machine.
  pub together: Vec<Patterns>,
  /// Whether a crash report names the functions. The test programs are larger
  /// then.
  pub function_names: bool,
}

impl Default for Settings {
  fn default() -> Self {
    let ignored = IGNORED.map(str::to_owned).to_vec();

    Self {
      runner: Runner::default(),
      ignore: Patterns::new(ignored).expect("the default patterns are valid"),
      watch: Patterns::default(),
      files: Vec::new(),
      together: Vec::new(),
      function_names: false,
    }
  }
}

/// Says which tests read which files.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FileRule {
  /// Patterns for paths, relative to the workspace.
  pub paths: Patterns,
  /// Patterns for test names, such as `my-crate::api users::*`.
  pub tests: Patterns,
}

/// The program that runs the tests.
#[derive(
  Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ValueEnum,
)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Runner {
  /// cargo-nextest, which runs each test in its own process
  #[default]
  Nextest,
  /// cargo test, which runs whole test programs, without doc tests
  CargoTest,
}

impl Settings {
  /// Whether a rule names the file.
  pub fn has_rule(&self, path: &str) -> bool {
    let mut rules = self.files.iter();
    rules.any(|rule| rule.paths.match_path(path))
  }

  /// Whether `ignore` leaves the file out. A file that a rule or `watch`
  /// names is never left out.
  pub fn ignores(&self, path: &str) -> bool {
    let is_wanted = self.has_rule(path) || self.watch.match_path(path);
    !is_wanted && self.ignore.match_path(path)
  }

  /// Reads the settings of a workspace, or of a package that is no
  /// workspace.
  pub(in crate::project) fn read(metadata: &Metadata) -> Result<Self> {
    let package = metadata.root_package().map(|package| &package.metadata);
    let places = [Some(&metadata.workspace_metadata), package];
    let found = places.into_iter().flatten().find_map(settings_in);

    let Some(value) = found else {
      return Ok(Self::default());
    };

    serde_json::from_value(value.clone())
      .context("the settings in [workspace.metadata.dissect] are not valid")
  }
}

fn settings_in(metadata: &Value) -> Option<&Value> {
  metadata.get("dissect")
}

#[cfg(test)]
#[path = "tests/settings.rs"]
mod tests;
