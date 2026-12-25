//! The summary files, one for each compiled crate.

use std::fs;
use std::path::Path;

use anyhow::{Result, ensure};
use rayon::prelude::*;

use crate::fingerprint::Summary;
use crate::storage;

/// The extension of a summary file.
const EXTENSION: &str = "summary";

/// The file beside the summaries that says that a crate has no line tables.
pub(super) const WITHOUT_LINES: &str = "without-lines";

/// Raise it when the layout of a summary changes. A build with other summaries
/// does not count then, because this program cannot read them.
pub(crate) const FORMAT: u32 = 3;

/// Writes the summary of one crate.
pub(super) fn write(
  folder: &Path,
  name: &str,
  summary: &Summary,
) -> Result<()> {
  storage::write(&folder.join(format!("{name}.{EXTENSION}")), summary)
}

/// Reads the summaries of all crates.
pub(super) fn read_all(folder: &Path) -> Result<Vec<Summary>> {
  let entries: Result<Vec<_>, _> = fs::read_dir(folder)?.collect();

  entries?
    .into_par_iter()
    .map(|entry| entry.path())
    .filter(|path| path.extension().is_some_and(|it| it == EXTENSION))
    .map(|path| read(&path))
    .collect()
}

/// Reads one summary. The numbers in a damaged file can name nothing.
fn read(path: &Path) -> Result<Summary> {
  let summary: Summary = storage::read(path)?;
  ensure!(summary.is_sound(), "{} is damaged", path.display());
  Ok(summary)
}

#[cfg(test)]
#[path = "tests/summaries.rs"]
mod tests;
