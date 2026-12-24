//! `cargo dissect plan`.

use std::fs::OpenOptions;
use std::io::Write;
use std::process::ExitCode;

use anyhow::{Context, Result, ensure};

use crate::cli::arguments::PlanOptions;
use crate::cli::state::{Analysis, Project};
use crate::execute::archive;
use crate::plan::{Bundle, Chunk, Limits, split};
use crate::project::{Runner, mark_generated};
use crate::report::{Summary, count};
use crate::select::Selection;

/// Builds the tests, selects them and writes the plan.
pub(in crate::cli) fn plan(options: &PlanOptions) -> Result<ExitCode> {
  let analysis = Project::open(&options.common)?.analyze()?;
  ensure!(
    analysis.project.runner() == Runner::Nextest,
    "a plan needs nextest, because cargo test cannot run a part of the tests"
  );

  let selection = if options.all {
    Selection::everything(&analysis.tests.active)
  } else {
    analysis.select()
  };

  // Show the selection before the slower steps.
  report(&Summary::new(&selection, analysis.words()), options)?;

  mark_generated(&options.out)?;
  let chunks = chunks(&analysis, &selection, options);

  // Pack the compiled tests for the other machines.
  if !chunks.is_empty() {
    let execution = analysis.project.execution(&[]);
    archive(execution, &Bundle::archive(&options.out))?;
  }

  println!(
    "{} in {}",
    count(chunks.len(), "part"),
    options.out.display()
  );
  analysis.into_bundle(chunks).write(&options.out)?;
  Ok(ExitCode::SUCCESS)
}

/// Prints the overview, and adds it to the summary file.
fn report(summary: &Summary, options: &PlanOptions) -> Result<()> {
  print!("{}", summary.text());

  if let Some(path) = &options.summary {
    let mut file = OpenOptions::new()
      .create(true)
      .append(true)
      .open(path)
      .with_context(|| format!("cannot write {}", path.display()))?;
    file.write_all(summary.markdown().as_bytes())?;
  }

  Ok(())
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
