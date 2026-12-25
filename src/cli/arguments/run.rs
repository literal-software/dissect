//! The options of `run` and `record`.

use std::path::PathBuf;

use clap::Args;

use super::Common;

/// The options of `run`.
#[derive(Debug, Args)]
pub(in crate::cli) struct RunOptions {
  #[command(flatten)]
  pub common: Common,

  /// Do not update the records
  #[arg(long, conflicts_with = "chunk")]
  pub no_record: bool,

  /// Add an overview in Markdown to this file
  #[arg(long, value_name = "FILE", conflicts_with = "chunk")]
  pub summary: Option<PathBuf>,

  /// Run a part of the plan in this folder
  #[arg(long, value_name = "FOLDER", requires = "chunk")]
  pub plan: Option<PathBuf>,

  /// The part of the plan to run, from 1
  #[arg(long, value_name = "NUMBER", requires = "plan")]
  pub chunk: Option<usize>,

  /// Where to write the results of the part
  #[arg(long, value_name = "FILE", requires = "chunk")]
  pub results: Option<PathBuf>,

  /// More arguments for the runner
  #[arg(last = true)]
  pub arguments: Vec<String>,
}

/// The options of `record`.
#[derive(Debug, Args)]
pub(in crate::cli) struct RecordOptions {
  #[command(flatten)]
  pub common: Common,

  /// Add an overview in Markdown to this file
  #[arg(long, value_name = "FILE")]
  pub summary: Option<PathBuf>,

  /// More arguments for the runner
  #[arg(last = true)]
  pub arguments: Vec<String>,
}
