//! `cargo dissect plan`.

use std::process::ExitCode;

use anyhow::{Result, ensure};

use crate::cli::arguments::PlanOptions;
use crate::cli::commands::overview::show;
use crate::cli::state::{Analysis, Project};
use crate::compile::{prune, restore_times};
use crate::execute::archive;
use crate::plan::{Bundle, Chunk, Limits, Plan, split};
use crate::project::{Runner, mark_generated};
use crate::report::{Summary, count, up_to_date};
use crate::select::Selection;
use crate::timings::{Phase, time};

/// Builds the tests, selects them and writes the plan.
pub(in crate::cli) fn plan(options: &PlanOptions) -> Result<ExitCode> {
  let mut project = Project::open(&options.common)?;
  ensure!(
    project.runner() == Runner::Nextest,
    "a plan needs nextest, because cargo test cannot run a part of the tests"
  );
  mark_generated(&options.out)?;

  // The record can show without a build that nothing changed.
  if !options.all && project.is_settled() {
    project.record.write(&Bundle::record(&options.out))?;
    return write_settled(project.record.len(), options);
  }

  if options.new_checkout {
    restore_times(&project.workspace)?;
  }

  let analysis = project.analyze()?;

  let selection = if options.all {
    Selection::everything(&analysis.tests.active)
  } else {
    analysis.select()
  };

  // Show the selection before the slower steps.
  let summary = Summary::new(&selection, analysis.words());
  show(
    &summary.text(),
    &summary.markdown(),
    options.summary.as_deref(),
  )?;
  let chunks = chunks(&analysis, &selection, options);

  // Pack the compiled tests for the other machines.
  if !chunks.is_empty() {
    let execution = analysis.project.execution(&[]);
    let file = Bundle::archive(&options.out);
    let selected = selection.selected();
    time(Phase::Pack, || archive(execution, &file, &selected))?;
  }

  // The folder of the build goes to the next run.
  if options.new_checkout {
    prune(&analysis.project.workspace, &analysis.build.crates)?;
  }

  println!(
    "{} in {}",
    count(chunks.len(), "part"),
    options.out.display()
  );
  analysis
    .project
    .record
    .write(&Bundle::record(&options.out))?;
  let bundle = Box::new(analysis.into_bundle(chunks));
  let plan = Plan::Tests(bundle);
  time(Phase::WritePlan, || plan.write(&options.out))?;
  Ok(ExitCode::SUCCESS)
}

/// Writes a plan without tests.
fn write_settled(tests: usize, options: &PlanOptions) -> Result<ExitCode> {
  let text = up_to_date(tests) + "\n";
  show(&text, &text, options.summary.as_deref())?;
  let plan = Plan::UpToDate(tests);
  time(Phase::WritePlan, || plan.write(&options.out))?;
  Ok(ExitCode::SUCCESS)
}

/// Divides the selected tests within the limits of the options.
fn chunks(
  analysis: &Analysis,
  selection: &Selection,
  options: &PlanOptions,
) -> Vec<Chunk> {
  let limits = Limits {
    target: options.target_time,
    chunks: options.max_jobs,
  };

  split(
    &selection.selected(),
    &analysis.project.record,
    &analysis.project.workspace.settings.together,
    limits,
  )
}
