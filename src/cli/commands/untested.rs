//! `cargo dissect untested`.

use std::process::ExitCode;

use anyhow::Result;

use crate::cli::arguments::UntestedOptions;
use crate::cli::state::Project;
use crate::coverage::Untested;
use crate::report::{UntestedList, untested as text};

/// Lists the functions that no recorded test ran.
pub(in crate::cli) fn untested(options: &UntestedOptions) -> Result<ExitCode> {
  let project = Project::open(&options.common)?;

  // Without a record, the answer needs no build.
  let found = if project.record.is_empty() {
    Untested::default()
  } else {
    project.analyze()?.untested(options.limit.as_deref())
  };

  if options.json {
    let list = UntestedList::new(&found);
    println!("{}", serde_json::to_string_pretty(&list)?);
  } else {
    print!("{}", text(&found));
  }

  Ok(ExitCode::SUCCESS)
}
