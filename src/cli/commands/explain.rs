//! `cargo dissect explain`.

use std::process::ExitCode;

use anyhow::{Result, bail};

use super::exit::selection_code;
use crate::cli::arguments::ExplainOptions;
use crate::cli::state::Project;
use crate::report::{count, explanation};
use crate::select::Decision;

/// The number of tests that one call explains.
const EXPLAINED: usize = 5;

/// Explains the decision for the tests that match a name.
pub(in crate::cli) fn explain(options: &ExplainOptions) -> Result<ExitCode> {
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

  let is_selected = found.iter().any(|it| it.is_selected());
  Ok(selection_code(options.exit_code, is_selected))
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
