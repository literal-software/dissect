//! The options of `status`, `explain`, `tests`, `report` and `untested`.

use std::num::NonZeroUsize;

use clap::Args;

use super::Common;

/// The options of `status`.
#[derive(Debug, Args)]
pub(in crate::cli) struct StatusOptions {
  #[command(flatten)]
  pub common: Common,

  /// Write every decision as JSON
  #[arg(long)]
  pub json: bool,

  /// End with the exit code 3 when at least one test is selected
  #[arg(long)]
  pub exit_code: bool,
}

/// The options of `explain`.
#[derive(Debug, Args)]
pub(in crate::cli) struct ExplainOptions {
  /// The name of the test, or a part of it
  pub test: String,

  /// End with the exit code 3 when at least one of the tests is selected
  #[arg(long)]
  pub exit_code: bool,

  #[command(flatten)]
  pub common: Common,
}

/// The options of `tests`.
#[derive(Debug, Args)]
pub(in crate::cli) struct LookupOptions {
  /// A part of the path of a function, or the path of a file from the root of
  /// the workspace
  pub name: String,

  #[command(flatten)]
  pub common: Common,

  /// Write the functions, the files and their tests as JSON
  #[arg(long)]
  pub json: bool,
}

/// The options of `report`.
#[derive(Debug, Args)]
pub(in crate::cli) struct ReportOptions {
  #[command(flatten)]
  pub common: Common,

  /// How many tests and functions to show
  #[arg(long, value_name = "N", default_value = "10", conflicts_with = "json")]
  pub top: NonZeroUsize,

  /// Write all tests and functions as JSON
  #[arg(long)]
  pub json: bool,
}

/// The options of `untested`.
#[derive(Debug, Args)]
pub(in crate::cli) struct UntestedOptions {
  /// Show only the functions whose path or file contains this text
  #[arg(value_name = "TEXT")]
  pub limit: Option<String>,

  #[command(flatten)]
  pub common: Common,

  /// Write the functions as JSON
  #[arg(long)]
  pub json: bool,
}
