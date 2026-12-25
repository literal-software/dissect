//! The command line.

mod common;
mod duration;
mod inspect;
mod prepare;
mod run;
mod split;

use clap::{Args, Parser, Subcommand};

pub(super) use common::Common;
pub(super) use inspect::{ExplainOptions, StatusOptions};
pub(super) use prepare::{
  CompileOptions, DependenciesOptions, MachinesOptions,
};
pub(super) use run::{RecordOptions, RunOptions};
pub(super) use split::{MergeOptions, PlanOptions};

/// Cargo starts `cargo-dissect dissect ...` for `cargo dissect ...`.
#[derive(Debug, Parser)]
#[command(name = "cargo", bin_name = "cargo")]
pub(super) enum Cargo {
  /// Run only the tests that your change affects
  #[command(version)]
  Dissect(Arguments),
}

/// The arguments after `cargo dissect`.
#[derive(Debug, Args)]
pub(super) struct Arguments {
  /// What to do
  #[command(subcommand)]
  pub command: Command,
}

/// The commands.
#[derive(Debug, Subcommand)]
pub(super) enum Command {
  /// Run the affected tests and update their records
  Run(RunOptions),
  /// Run every test and record it again
  Record(RecordOptions),
  /// Show which tests a run would select
  Status(StatusOptions),
  /// Show why a test is selected or skipped
  Explain(ExplainOptions),
  /// Choose how many machines a change needs, without a build
  Machines(MachinesOptions),
  /// Compile only the packages from outside the workspace
  Dependencies(DependenciesOptions),
  /// Compile the test programs of several shards together
  Compile(CompileOptions),
  /// Build once and split the affected tests for several machines
  Plan(PlanOptions),
  /// Merge the results of all machines into the record
  Merge(MergeOptions),
}

#[cfg(test)]
#[path = "tests/arguments.rs"]
mod tests;
