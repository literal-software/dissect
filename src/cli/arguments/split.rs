//! The options of `plan` and `merge`.

use std::path::PathBuf;
use std::time::Duration;

use clap::Args;

use super::Common;
use super::duration::duration;

/// The options of `plan`.
#[derive(Debug, Args)]
pub(in crate::cli) struct PlanOptions {
  #[command(flatten)]
  pub common: Common,

  /// Where to write the plan
  #[arg(long, value_name = "FOLDER", default_value = "dissect-plan")]
  pub out: PathBuf,

  /// How long the tests of one part may take, added up
  #[arg(long, value_name = "TIME", default_value = "2m")]
  #[arg(value_parser = duration)]
  pub target_time: Duration,

  /// The highest number of parts
  #[arg(long, value_name = "NUMBER", default_value_t = 8)]
  pub max_jobs: usize,

  /// Select every test
  #[arg(long)]
  pub all: bool,

  /// Use the target folder of an earlier run for files from a new checkout.
  /// This changes the times of the files and deletes unused dependencies
  #[arg(long)]
  pub new_checkout: bool,

  /// Add an overview in Markdown to this file
  #[arg(long, value_name = "FILE")]
  pub summary: Option<PathBuf>,
}

/// The options of `merge`.
#[derive(Debug, Args)]
pub(in crate::cli) struct MergeOptions {
  /// The result files of the parts
  pub results: Vec<PathBuf>,

  /// The folder of the plan
  #[arg(long, value_name = "FOLDER", default_value = "dissect-plan")]
  pub plan: PathBuf,

  /// The file with the records of the tests
  #[arg(long, value_name = "FILE", env = "CARGO_DISSECT_RECORD_FILE")]
  pub record_file: Option<PathBuf>,
}
