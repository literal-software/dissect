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

  /// Another file with records, such as those of the main branch. A test does
  /// not run when it passed on the same code in one of the two
  #[arg(long, value_name = "FILE", conflicts_with = "other_records")]
  pub other_record_file: Option<PathBuf>,

  /// The folder with the other record file for each shard
  #[arg(long, value_name = "FOLDER", requires = "records")]
  pub other_records: Option<PathBuf>,
}
