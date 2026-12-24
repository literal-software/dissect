//! The options of `status` and `explain`.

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
}

/// The options of `explain`.
#[derive(Debug, Args)]
pub(in crate::cli) struct ExplainOptions {
  /// The name of the test, or a part of it
  pub test: String,

  #[command(flatten)]
  pub common: Common,
}
