//! The options that most commands share.

use std::path::PathBuf;

use clap::Args;

use crate::project::{BuildOptions, Runner};

/// The options of every command that builds the tests.
#[derive(Debug, Clone, Args)]
pub(in crate::cli) struct Common {
  /// What to build
  #[command(flatten)]
  pub build: BuildOptions,

  /// The program that runs the tests
  #[arg(long, value_enum)]
  pub runner: Option<Runner>,

  /// Run the tests with #[ignore] too
  #[arg(long)]
  pub include_ignored: bool,

  /// The file with the records of the tests
  #[arg(long, value_name = "FILE", env = "CARGO_DISSECT_RECORD_FILE")]
  pub record_file: Option<PathBuf>,

  /// The folder with one record file for each shard
  #[arg(long, value_name = "FOLDER", conflicts_with = "record_file")]
  pub records: Option<PathBuf>,
}
