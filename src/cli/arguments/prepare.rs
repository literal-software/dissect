//! The options of `machines` and `dependencies`.

use std::path::PathBuf;

use clap::Args;

use super::Common;
use crate::project::BuildOptions;

/// The options of `machines`.
#[derive(Debug, Args)]
pub(in crate::cli) struct MachinesOptions {
  #[command(flatten)]
  pub common: Common,

  /// The number of affected tests for each machine
  #[arg(long, value_name = "NUMBER", default_value_t = 100)]
  pub tests_per_machine: usize,

  /// The highest number of machines. It is also the number of shards
  #[arg(long, value_name = "NUMBER", default_value_t = 8)]
  pub max_machines: usize,

  /// Count every test
  #[arg(long)]
  pub all: bool,

  /// Write the result as JSON to this file
  #[arg(long, value_name = "FILE")]
  pub out: Option<PathBuf>,
}

/// The options of `dependencies`.
#[derive(Debug, Args)]
pub(in crate::cli) struct DependenciesOptions {
  /// What to build
  #[command(flatten)]
  pub build: BuildOptions,
}
