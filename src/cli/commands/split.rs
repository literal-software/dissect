//! `cargo dissect plan`, `run --chunk` and `merge`.

use std::collections::BTreeSet;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result, ensure};

use crate::cli::analysis::Project;
use crate::cli::arguments::{Common, MergeOptions, PlanOptions, RunOptions};
use crate::compile::wrapper::exit_code;
use crate::execute::{Execution, archive, run_archive};
use crate::plan::{Bundle, Limits, split};
use crate::project::{Runner, Workspace, mark_generated};
use crate::record::{TestId, Trace};
use crate::report::{Summary, count};
use crate::select::Selection;
use crate::storage;

/// Builds the tests, selects them and writes the plan.
pub fn plan(options: &PlanOptions) -> Result<ExitCode> {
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
  let limits = Limits {
    target: options.target_time,
    chunks: options.max_jobs,
  };
  let chunks = split(
    &selection.selected(),
    &analysis.project.record,
    &analysis.project.workspace.settings.together,
    limits,
  );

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

/// Runs one part of a plan.
pub fn chunk(options: &RunOptions) -> Result<ExitCode> {
  let (Some(folder), Some(number)) = (&options.plan, options.chunk) else {
    anyhow::bail!("a part needs a plan and a number");
  };

  let bundle = Bundle::read(folder)?;
  let execution = Execution {
    workspace: &Workspace::find(&bundle.options)?,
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

/// Merges the results of all parts into the record.
pub fn merge(options: &MergeOptions) -> Result<ExitCode> {
  let bundle = Bundle::read(&options.plan)?;
  let mut project = Project::open(&Common {
    build: bundle.options.clone(),
    runner: Some(Runner::Nextest),
    include_ignored: bundle.include_ignored,
    record_file: options.record_file.clone(),
  })?;
  let traces = read_results(options, &bundle)?;
  let verdict = Verdict::of(&bundle, &traces);

  // Update the record before the verdict, so a failure loses nothing.
  let mut record = std::mem::take(&mut project.record);
  record.update(bundle.snapshot(), &bundle.all_tests, traces);
  project.record = record;
  project.settle(&bundle);
  project.record.write(&project.record_file)?;

  verdict.print();
  Ok(verdict.exit_code())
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

/// Reads the given files, or those that the parts wrote into the plan.
fn read_results(options: &MergeOptions, bundle: &Bundle) -> Result<Vec<Trace>> {
  let mut paths = options.results.clone();

  if paths.is_empty() {
    let numbers = 1..=bundle.chunks.len();
    let files = numbers.map(|number| results_file(&options.plan, number));
    paths = files.filter(|file| file.exists()).collect();
  }

  let mut traces = Vec::new();

  for path in &paths {
    traces.extend(storage::read::<Vec<Trace>>(path)?);
  }

  Ok(traces)
}

fn results_file(folder: &Path, number: usize) -> PathBuf {
  folder.join(format!("results-{number}"))
}

/// How the run ended on all machines together.
struct Verdict {
  passed: usize,
  failed: Vec<TestId>,
  /// The selected tests without a result. Their machine stopped early.
  missing: Vec<TestId>,
}

impl Verdict {
  fn of(bundle: &Bundle, traces: &[Trace]) -> Self {
    let failed = traces.iter().filter(|trace| !trace.passed);
    let ended: BTreeSet<_> = traces.iter().map(|trace| &trace.test).collect();
    let selected = bundle.chunks.iter().flat_map(|chunk| &chunk.tests);

    Self {
      passed: traces.iter().filter(|trace| trace.passed).count(),
      failed: failed.map(|trace| trace.test.clone()).collect(),
      missing: selected.filter(|it| !ended.contains(it)).cloned().collect(),
    }
  }

  fn print(&self) {
    println!("{} passed", count(self.passed, "test"));

    for (tests, end) in [(&self.failed, "failed"), (&self.missing, "not run")] {
      for test in tests {
        println!("{end}: {test}");
      }
    }
  }

  fn exit_code(&self) -> ExitCode {
    let complete = self.failed.is_empty() && self.missing.is_empty();
    if complete {
      ExitCode::SUCCESS
    } else {
      ExitCode::FAILURE
    }
  }
}
