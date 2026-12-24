//! `cargo dissect status` and `cargo dissect explain`.

use std::process::ExitCode;

use anyhow::{Result, bail};

use crate::cli::analysis::Project;
use crate::cli::arguments::{ExplainOptions, StatusOptions};
use crate::report::{Decisions, Summary, count, explanation};
use crate::select::Decision;

/// The number of tests that one call explains.
const EXPLAINED: usize = 5;

/// Shows the selection without running a test.
pub fn status(options: &StatusOptions) -> Result<ExitCode> {
  let analysis = Project::open(&options.common)?.analyze()?;
  let selection = analysis.select();

  if options.json {
    let decisions = Decisions::new(&selection, analysis.words());
    println!("{}", serde_json::to_string_pretty(&decisions)?);
  } else {
    print!("{}", Summary::new(&selection, analysis.words()).text());
  }

  Ok(ExitCode::SUCCESS)
}

/// Explains the decision for the tests that match a name.
pub fn explain(options: &ExplainOptions) -> Result<ExitCode> {
  let analysis = Project::open(&options.common)?.analyze()?;
  let selection = analysis.select();
  let found = matching(&selection.decisions, &options.test);

  if found.is_empty() {
    bail!("no test has the name `{}`", options.test);
  }

  for decision in found.iter().take(EXPLAINED) {
    print!("{}", explanation(decision, analysis.words()));
  }

  if let Some(rest) = found.len().checked_sub(EXPLAINED + 1) {
    println!("and {}", count(rest + 1, "more test"));
  }

  Ok(ExitCode::SUCCESS)
}

/// The tests that end with this name, or else those that contain it.
fn matching<'a>(decisions: &'a [Decision], text: &str) -> Vec<&'a Decision> {
  let inner = format!("::{text}");
  let is_exact = |decision: &&Decision| {
    let name = &decision.test.name;
    name == text || name.ends_with(&inner) || decision.test.to_string() == text
  };
  let exact: Vec<_> = decisions.iter().filter(is_exact).collect();

  if !exact.is_empty() {
    return exact;
  }

  let contains =
    |decision: &&Decision| decision.test.to_string().contains(text);
  decisions.iter().filter(contains).collect()
}
