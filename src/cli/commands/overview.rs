//! Shows the overview of a run.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use anyhow::{Context, Result};

/// Prints the overview, and adds it to the summary file.
pub(super) fn show(
  text: &str,
  markdown: &str,
  file: Option<&Path>,
) -> Result<()> {
  print!("{text}");

  if let Some(path) = file {
    let mut file = OpenOptions::new()
      .create(true)
      .append(true)
      .open(path)
      .with_context(|| format!("cannot write {}", path.display()))?;
    file.write_all(markdown.as_bytes())?;
  }

  Ok(())
}
