//! `cargo dissect merge`.

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::Result;

use super::results_file;
use super::verdict::Verdict;
use crate::cli::arguments::MergeOptions;
use crate::plan::{Bundle, Plan};
use crate::project::Workspace;
use crate::record::{Record, Trace};
use crate::report::up_to_date;
use crate::select::Selection;
use crate::storage;
use crate::timings::{Phase, time};

/// Merges the results of all parts into the record.
pub(in crate::cli) fn merge(options: &MergeOptions) -> Result<ExitCode> {
  let bundle = match time(Phase::ReadPlan, || Plan::read(&options.plan))? {
    Plan::UpToDate(tests) => {
      if let Some(file) = &options.record_file {
        Record::read(&Bundle::record(&options.plan))?.write(file)?;
      }

      println!("{}", up_to_date(tests));
      return Ok(ExitCode::SUCCESS);
    }
    Plan::Tests(bundle) => bundle,
  };

  let record_file = record_file(options, &bundle)?;
  let traces = read_results(options, &bundle)?;
  let verdict = Verdict::of(&bundle, &traces);

  // Update the record before the verdict, so a failure loses nothing.
  let plan_record = Bundle::record(&options.plan);
  let mut record = time(Phase::Record, || Record::read(&plan_record))?;
  time(Phase::WriteRecord, || {
    record.update(bundle.snapshot(), &bundle.all_tests, traces);
  });
  record.settled = is_complete(&record, &bundle).then_some(bundle.state);
  time(Phase::WriteRecord, || record.write(&record_file))?;

  verdict.print();
  Ok(verdict.exit_code())
}

fn record_file(options: &MergeOptions, bundle: &Bundle) -> Result<PathBuf> {
  match &options.record_file {
    Some(file) => Ok(file.clone()),
    None => {
      let find = || Workspace::find_alone(&bundle.options);
      Ok(time(Phase::Workspace, find)?.record_file())
    }
  }
}

/// Whether every test has passed on the state of the plan.
fn is_complete(record: &Record, bundle: &Bundle) -> bool {
  let active = &bundle.active_tests;
  let selection = time(Phase::Selection, || {
    Selection::between(record, bundle.snapshot(), active)
  });
  selection.selected().is_empty()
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
