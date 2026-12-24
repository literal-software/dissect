//! `cargo dissect merge`.

use std::process::ExitCode;

use anyhow::Result;

use super::results_file;
use super::verdict::Verdict;
use crate::cli::arguments::{Common, MergeOptions};
use crate::cli::state::Project;
use crate::plan::{Bundle, Plan};
use crate::project::Runner;
use crate::record::Trace;
use crate::report::up_to_date;
use crate::storage;

/// Merges the results of all parts into the record.
pub(in crate::cli) fn merge(options: &MergeOptions) -> Result<ExitCode> {
  let bundle = match Plan::read(&options.plan)? {
    Plan::UpToDate(tests) => {
      println!("{}", up_to_date(tests));
      return Ok(ExitCode::SUCCESS);
    }
    Plan::Tests(bundle) => bundle,
  };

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
