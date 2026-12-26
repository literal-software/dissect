//! `cargo dissect status`.

use std::process::ExitCode;

use anyhow::Result;

use super::exit::selection_code;
use crate::cli::arguments::StatusOptions;
use crate::cli::state::Project;
use crate::report::{Decisions, Summary};

/// Shows the selection without running a test.
pub(in crate::cli) fn status(options: &StatusOptions) -> Result<ExitCode> {
  let analysis = Project::open(&options.common)?.analyze()?;
  let selection = analysis.select();

  if options.json {
    let decisions = Decisions::new(&selection, analysis.words());
    println!("{}", serde_json::to_string_pretty(&decisions)?);
  } else {
    print!("{}", Summary::new(&selection, analysis.words()).text());
  }

  let is_selected = !selection.selected().is_empty();
  Ok(selection_code(options.exit_code, is_selected))
}
