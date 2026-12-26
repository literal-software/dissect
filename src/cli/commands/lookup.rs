//! `cargo dissect tests`.

use std::path::Path;
use std::process::ExitCode;

use anyhow::Result;

use crate::cli::arguments::LookupOptions;
use crate::cli::state::Project;
use crate::project::relative;
use crate::report::Lookup;

/// Shows the tests that ran a function or that can read a file. It compiles
/// nothing.
pub(in crate::cli) fn lookup(options: &LookupOptions) -> Result<ExitCode> {
  let project = Project::open(&options.common)?;
  let path = relative(&project.workspace.root, Path::new(&options.name));
  let readers = project.readers(&path)?;
  let found = Lookup::new(&project.record, &options.name, &path, readers);

  if options.json {
    println!("{}", serde_json::to_string_pretty(&found)?);
  } else {
    print!("{}", found.text());
  }

  Ok(ExitCode::SUCCESS)
}
