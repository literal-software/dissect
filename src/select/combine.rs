//! Joins the records of two branches.
//!
//! A pull request has a record of its own, and the main branch has another
//! one. Each entry counts alone: a test passes when all that it used in a
//! recorded run is still the same. So a test needs a matching entry in only
//! one of the two records.

use std::collections::BTreeSet;

use super::{Decision, Reason, Selection};
use crate::record::{Record, Snapshot, TestId};

/// Gives the record with those entries of the other one that match the build
/// better.
pub(crate) fn combine(
  mut record: Record,
  other: Record,
  snapshot: Snapshot<'_>,
  tests: &BTreeSet<TestId>,
) -> Record {
  let counts =
    |it: &Record| !it.is_empty() && it.environment == *snapshot.environment;

  if !counts(&other) {
    return record;
  }

  if !counts(&record) {
    return other;
  }

  // No entry can replace a failure: the test then depends on more than the
  // record shows.
  let selection = Selection::between(&record, snapshot, tests);
  let can_match =
    |it: &&Decision| it.is_selected() && !it.reasons.contains(&Reason::Failed);
  let open = selection.decisions.iter().filter(can_match);
  let open = open.map(|it| it.test.clone()).collect();

  // Take the entries that match in the other record.
  let selection = Selection::between(&other, snapshot, &open);
  let matching = selection.decisions.iter().filter(|it| !it.is_selected());
  record.adopt(&other, matching.map(|it| &it.test));
  record
}

#[cfg(test)]
#[path = "tests/combine.rs"]
mod tests;
