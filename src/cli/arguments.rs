//! The command line.

use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand};

use crate::project::{BuildOptions, Runner};

/// Cargo starts `cargo-dissect dissect ...` for `cargo dissect ...`.
#[derive(Debug, Parser)]
#[command(name = "cargo", bin_name = "cargo")]
pub enum Cargo {
  /// Run only the tests that your change affects
  #[command(version)]
  Dissect(Arguments),
}

/// The arguments after `cargo dissect`.
#[derive(Debug, Args)]
pub struct Arguments {
  /// What to do
  #[command(subcommand)]
  pub command: Command,
}

/// The commands.
#[derive(Debug, Subcommand)]
pub enum Command {
  /// Run the affected tests and update their records
  Run(RunOptions),
  /// Run every test and record it again
  Record(RecordOptions),
  /// Show which tests a run would select
  Status(StatusOptions),
  /// Show why a test is selected or skipped
  Explain(ExplainOptions),
  /// Build once and split the affected tests for several machines
  Plan(PlanOptions),
  /// Merge the results of all machines into the record
  Merge(MergeOptions),
}

/// The options of every command that builds the tests.
#[derive(Debug, Clone, Args)]
pub struct Common {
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
}

/// The options of `run`.
#[derive(Debug, Args)]
pub struct RunOptions {
  #[command(flatten)]
  pub common: Common,

  /// Do not update the records
  #[arg(long, conflicts_with = "chunk")]
  pub no_record: bool,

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
pub struct RecordOptions {
  #[command(flatten)]
  pub common: Common,

  /// More arguments for the runner
  #[arg(last = true)]
  pub arguments: Vec<String>,
}

/// The options of `status`.
#[derive(Debug, Args)]
pub struct StatusOptions {
  #[command(flatten)]
  pub common: Common,

  /// Write every decision as JSON
  #[arg(long)]
  pub json: bool,
}

/// The options of `explain`.
#[derive(Debug, Args)]
pub struct ExplainOptions {
  /// The name of the test, or a part of it
  pub test: String,

  #[command(flatten)]
  pub common: Common,
}

/// The options of `plan`.
#[derive(Debug, Args)]
pub struct PlanOptions {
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

  /// Add an overview in Markdown to this file
  #[arg(long, value_name = "FILE")]
  pub summary: Option<PathBuf>,
}

/// The options of `merge`.
#[derive(Debug, Args)]
pub struct MergeOptions {
  /// The result files of the parts
  pub results: Vec<PathBuf>,

  /// The folder of the plan
  #[arg(long, value_name = "FOLDER", default_value = "dissect-plan")]
  pub plan: PathBuf,

  /// The file with the records of the tests
  #[arg(long, value_name = "FILE", env = "CARGO_DISSECT_RECORD_FILE")]
  pub record_file: Option<PathBuf>,
}

/// Reads a time such as `90s`, `2m` or `1h`.
fn duration(text: &str) -> Result<Duration> {
  let split = text.find(|it: char| !it.is_ascii_digit());
  let (number, unit) = text.split_at(split.unwrap_or(text.len()));
  let number: u64 = number
    .parse()
    .context("a time starts with a number, such as 2m")?;

  let seconds = match unit {
    "s" | "" => 1,
    "m" => 60,
    "h" => 60 * 60,
    _ => bail!("`{unit}` is not a unit of time. Use s, m or h"),
  };

  Ok(Duration::from_secs(number.saturating_mul(seconds)))
}

#[cfg(test)]
#[path = "arguments_tests.rs"]
mod tests;
