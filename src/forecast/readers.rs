//! Finds the tests that a change to a file affects while they run.

use std::collections::BTreeSet;

use super::places::RanFiles;
use crate::project::Readable;
use crate::record::{Record, TestId};

/// The tests that can read the file, by the same rules as the selection. The
/// names of the functions show the source files that a test ran.
pub(crate) fn readers<'a>(
  record: &'a Record,
  readable: &Readable<'_>,
  crates: &[(String, String)],
  path: &str,
) -> BTreeSet<&'a TestId> {
  let ran = RanFiles::new(record, crates);
  let passed = record.passed();

  passed
    .filter(|(_, passed)| passed.files.contains(path))
    .filter(|(test, passed)| readable.counts(path, test, &ran.of(passed)))
    .map(|(test, _)| test)
    .collect()
}

#[cfg(test)]
#[path = "tests/readers.rs"]
mod tests;
