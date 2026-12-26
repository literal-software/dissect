//! `cargo dissect report`.

use std::process::ExitCode;

use anyhow::Result;

use crate::cli::arguments::ReportOptions;
use crate::cli::state::Project;
use crate::report::Ranking;

/// Shows the slowest tests and the functions that select the most tests. It
/// compiles nothing.
pub(in crate::cli) fn report(options: &ReportOptions) -> Result<ExitCode> {
  let project = Project::open(&options.common)?;
  let ranking = Ranking::new(&project.record);

  if options.json {
    println!("{}", serde_json::to_string_pretty(&ranking)?);
  } else {
    print!("{}", ranking.text(options.top.get()));
  }

  Ok(ExitCode::SUCCESS)
}
