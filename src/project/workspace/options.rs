//! The Cargo options that select what is built.

use clap::Args;
use serde::{Deserialize, Serialize};

use super::Shard;
use crate::fingerprint::{Digest, Hasher};

/// The Cargo options that select packages, features and a profile.
#[derive(Debug, Clone, Default, PartialEq, Args, Serialize, Deserialize)]
#[command(next_help_heading = "Build options")]
pub(crate) struct BuildOptions {
  /// Test only this package
  #[arg(short, long, value_name = "NAME")]
  pub package: Vec<String>,

  /// Test all packages of the workspace
  #[arg(long)]
  pub workspace: bool,

  /// Leave out this package
  #[arg(long, value_name = "NAME", requires = "workspace")]
  pub exclude: Vec<String>,

  /// Test only the libraries, and the programs of `--test`
  #[arg(long)]
  pub lib: bool,

  /// Test only this test program, and the libraries with `--lib`
  #[arg(id = "program", long = "test", value_name = "NAME")]
  pub test: Vec<String>,

  /// Enable these features
  #[arg(short = 'F', long, value_name = "NAMES")]
  pub features: Vec<String>,

  /// Enable all features
  #[arg(long)]
  pub all_features: bool,

  /// Disable the default features
  #[arg(long)]
  pub no_default_features: bool,

  /// Build with this Cargo profile
  #[arg(long, value_name = "NAME")]
  pub cargo_profile: Option<String>,

  /// Fail when Cargo.lock is out of date
  #[arg(long)]
  pub locked: bool,

  /// Keep the function names that a backtrace shows
  #[arg(long, env = "CARGO_DISSECT_FUNCTION_NAMES")]
  pub function_names: bool,

  /// Compile and run only the test programs of one machine out of several
  #[arg(long, value_name = "NUMBER/TOTAL")]
  pub shard: Option<Shard>,
}

impl BuildOptions {
  /// The arguments for `cargo test`.
  pub fn for_cargo(&self) -> Vec<String> {
    self.arguments("--profile")
  }

  /// The arguments for `cargo nextest`, which uses `--profile` for its own
  /// profiles.
  pub fn for_nextest(&self) -> Vec<String> {
    self.arguments("--cargo-profile")
  }

  /// The options that decide which packages a build has and how it compiles
  /// them. The results of a run are valid only for the same options.
  pub fn scope(&self) -> Vec<String> {
    let build = Self {
      locked: false,
      ..self.clone()
    };

    build.for_cargo()
  }

  /// The options of the test programs that this build has. The list is empty
  /// when it has all of them.
  pub(super) fn programs(&self) -> Vec<Vec<String>> {
    let library = self.lib.then(|| vec!["--lib".to_owned()]);
    let tests = self.test.iter();
    let tests = tests.map(|name| vec!["--test".to_owned(), name.clone()]);
    library.into_iter().chain(tests).collect()
  }

  /// A folder name for these options. Each set of options has its own build.
  /// The shards share it, because they compile the same libraries. So do the
  /// options that name test programs.
  pub(super) fn folder(&self) -> String {
    let build = Self {
      lib: false,
      test: Vec::new(),
      shard: None,
      locked: false,
      function_names: false,
      ..self.clone()
    };

    if build == Self::default() {
      return "default".to_owned();
    }

    let mut hasher = Hasher::default();
    build
      .for_cargo()
      .iter()
      .for_each(|argument| hasher.field(argument));
    let digest: Digest = hasher.finish();
    digest.to_string()[..12].to_owned()
  }

  fn arguments(&self, profile_flag: &str) -> Vec<String> {
    let mut arguments = Vec::new();
    let mut pairs = |flag: &str, values: &[String]| {
      for value in values {
        arguments.extend([flag.to_owned(), value.clone()]);
      }
    };

    pairs("--package", &self.package);
    pairs("--exclude", &self.exclude);
    pairs("--features", &self.features);
    pairs(profile_flag, self.cargo_profile.as_slice());

    let switches = [
      (self.workspace, "--workspace"),
      (self.all_features, "--all-features"),
      (self.no_default_features, "--no-default-features"),
      (self.locked, "--locked"),
    ];
    let enabled = switches.iter().filter(|(enabled, _)| *enabled);
    arguments.extend(enabled.map(|(_, flag)| (*flag).to_owned()));

    arguments
  }
}

#[cfg(test)]
#[path = "tests/options.rs"]
mod tests;
