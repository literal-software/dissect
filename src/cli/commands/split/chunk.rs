//! `cargo dissect run --chunk`.

use std::process::ExitCode;

use anyhow::{Result, bail};

use super::results_file;
use crate::cli::arguments::RunOptions;
use crate::execute::{Execution, run_archive};
use crate::plan::{Bundle, Plan};
use crate::process::exit_code;
use crate::project::{Runner, Workspace};
use crate::storage;

/// Runs one part of a plan.
pub(in crate::cli) fn chunk(options: &RunOptions) -> Result<ExitCode> {
  let (Some(folder), Some(number)) = (&options.plan, options.chunk) else {
    bail!("a part needs a plan and a number");
  };

  let bundle = Plan::read(folder)?.into_tests()?;
  let execution = Execution {
    workspace: &Workspace::find_alone(&bundle.options)?,
    options: &bundle.options,
    runner: Runner::Nextest,
    include_ignored: bundle.include_ignored,
    arguments: &options.arguments,
  };

  let tests = &bundle.chunk(number)?.tests;
  let finished = run_archive(execution, &Bundle::archive(folder), tests)?;

  // Keep the results, also when a test failed.
  let results = options.results.clone();
  let results = results.unwrap_or_else(|| results_file(folder, number));
  storage::write(&results, &finished.traces)?;
  Ok(exit_code(finished.status))
}
