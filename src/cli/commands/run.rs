//! `cargo dissect run` and `cargo dissect record`.

use std::path::Path;
use std::process::ExitCode;

use anyhow::Result;

use super::overview::show;
use crate::cli::arguments::{RecordOptions, RunOptions};
use crate::cli::state::{Analysis, Project};
use crate::process::exit_code;
use crate::report::{Summary, up_to_date};
use crate::select::Selection;
use crate::timings::{Phase, time};

/// Says why the record has no results of a run.
const PARTIAL_RUN: &str = "cargo-dissect: The arguments after `--` can leave \
  out tests. The record stays the same.";

/// Runs the affected tests.
pub(in crate::cli) fn run(options: &RunOptions) -> Result<ExitCode> {
  let mut project = Project::open(&options.common)?;

  if project.is_settled() {
    let text = up_to_date(project.record.len()) + "\n";
    show(&text, &text, options.summary.as_deref())?;

    if !options.no_record {
      project.keep_record()?;
    }

    return Ok(ExitCode::SUCCESS);
  }

  let analysis = project.analyze()?;
  let selection = analysis.select();
  overview(&analysis, &selection, options.summary.as_deref())?;
  execute(analysis, &selection, &options.arguments, !options.no_record)
}

/// Runs every test.
pub(in crate::cli) fn record(options: &RecordOptions) -> Result<ExitCode> {
  let analysis = Project::open(&options.common)?.analyze()?;
  let selection = Selection::everything(&analysis.tests.active);
  overview(&analysis, &selection, options.summary.as_deref())?;
  execute(analysis, &selection, &options.arguments, true)
}

fn overview(
  analysis: &Analysis,
  selection: &Selection,
  file: Option<&Path>,
) -> Result<()> {
  let summary = Summary::new(selection, analysis.words());
  show(&summary.text(), &summary.markdown(), file)
}

fn execute(
  mut analysis: Analysis,
  selection: &Selection,
  arguments: &[String],
  keep_results: bool,
) -> Result<ExitCode> {
  let selected = selection.selected();
  let mut traces = Vec::new();
  let mut code = ExitCode::SUCCESS;

  if !selected.is_empty() {
    // Ctrl-C stops the runner. This program goes on, to keep the results of
    // the tests that ended.
    ctrlc::set_handler(|| {})?;
    let execution = analysis.project.execution(arguments);
    let finished = time(Phase::TestRun, || {
      execution.run(&analysis.build.programs, &selected)
    })?;
    traces = finished.traces;
    code = exit_code(finished.status);

    if keep_results && execution.can_hide_tests() {
      eprintln!("{PARTIAL_RUN}");
      return Ok(code);
    }
  }

  if keep_results {
    analysis.update(traces)?;
  }

  Ok(code)
}
