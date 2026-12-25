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
use crate::timings::{Phase, time};

/// Runs one part of a plan.
pub(in crate::cli) fn chunk(options: &RunOptions) -> Result<ExitCode> {
  let (Some(folder), Some(number)) = (&options.plan, options.chunk) else {
    bail!("a part needs a plan and a number");
  };

  let bundle = time(Phase::ReadPlan, || Plan::read(folder))?.into_tests()?;
  let find = || Workspace::find_alone(&bundle.options);
  let execution = Execution {
    workspace: &time(Phase::Workspace, find)?,
    options: &bundle.options,
    runner: Runner::Nextest,
    include_ignored: bundle.include_ignored,
    arguments: &options.arguments,
  };

  let tests = &bundle.chunk(number)?.tests;
  let archive = Bundle::archive(folder);
  let run = || run_archive(execution, &archive, tests);
  let finished = time(Phase::TestRun, run)?;

  // Keep the results, also when a test failed.
  let results = options.results.clone();
  let results = results.unwrap_or_else(|| results_file(folder, number));
  storage::write(&results, &finished.traces)?;
  Ok(exit_code(finished.status))
}
