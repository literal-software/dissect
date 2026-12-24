//! `cargo dissect run` and `cargo dissect record`.

use std::process::ExitCode;

use anyhow::Result;

use crate::cli::arguments::{RecordOptions, RunOptions};
use crate::cli::state::{Analysis, Project};
use crate::process::exit_code;
use crate::report::{Summary, count};
use crate::select::Selection;

/// Runs the affected tests.
pub(in crate::cli) fn run(options: &RunOptions) -> Result<ExitCode> {
  let project = Project::open(&options.common)?;

  if project.is_settled() {
    let tests = count(project.record.len(), "test");
    println!("Nothing changed. {tests} up to date");
    return Ok(ExitCode::SUCCESS);
  }

  let analysis = project.analyze()?;
  let selection = analysis.select();
  execute(analysis, &selection, &options.arguments, !options.no_record)
}

/// Runs every test.
pub(in crate::cli) fn record(options: &RecordOptions) -> Result<ExitCode> {
  let analysis = Project::open(&options.common)?.analyze()?;
  let selection = Selection::everything(&analysis.tests.active);
  execute(analysis, &selection, &options.arguments, true)
}

fn execute(
  mut analysis: Analysis,
  selection: &Selection,
  arguments: &[String],
  keep_results: bool,
) -> Result<ExitCode> {
  print!("{}", Summary::new(selection, analysis.words()).text());

  let selected = selection.selected();
  let mut traces = Vec::new();
  let mut code = ExitCode::SUCCESS;

  if !selected.is_empty() {
    // Ctrl-C stops the runner. This program goes on, to keep the results of
    // the tests that ended.
    ctrlc::set_handler(|| {})?;
    let execution = analysis.project.execution(arguments);
    let finished = execution.run(&analysis.build.programs, &selected)?;
    traces = finished.traces;
    code = exit_code(finished.status);
  }

  if keep_results {
    analysis.update(traces)?;
  }

  Ok(code)
}
