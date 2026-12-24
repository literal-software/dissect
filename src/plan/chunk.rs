//! Groups tests so that each machine has about the same amount of work.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::project::Patterns;
use crate::record::{Record, TestId};

/// The time of a test when no test has a known time.
const UNKNOWN_MILLIS: u64 = 100;

/// The tests of one machine.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Chunk {
  /// The tests.
  pub tests: BTreeSet<TestId>,
  /// The expected time of all tests together, in milliseconds.
  pub millis: u64,
}

/// How far a run is split.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Limits {
  /// The time that the tests of one chunk may take, added up.
  pub target: Duration,
  /// The highest number of chunks.
  pub chunks: usize,
}

/// Splits the tests into as few chunks as the target time allows.
pub(crate) fn split(
  tests: &BTreeSet<TestId>,
  record: &Record,
  together: &[Patterns],
  limits: Limits,
) -> Vec<Chunk> {
  if tests.is_empty() {
    return Vec::new();
  }

  // Use as few chunks as the target time allows.
  let mut groups = groups(tests, &Times::new(tests, record), together);
  let total: u64 = groups.iter().map(|group| group.millis).sum();
  let target = u64::try_from(limits.target.as_millis()).unwrap_or(u64::MAX);
  let wanted = usize::try_from(total.div_ceil(target.max(1)));
  let most = limits.chunks.clamp(1, groups.len());
  let mut chunks =
    vec![Chunk::default(); wanted.unwrap_or(most).clamp(1, most)];

  // The longest group goes first, always to the chunk with the least work.
  groups.sort_by_key(|group| std::cmp::Reverse(group.millis));

  for group in groups {
    if let Some(chunk) = chunks.iter_mut().min_by_key(|it| it.millis) {
      chunk.millis += group.millis;
      chunk.tests.extend(group.tests);
    }
  }

  chunks
}

/// The expected time of each test.
struct Times<'a> {
  record: &'a Record,
  average: u64,
}

impl<'a> Times<'a> {
  fn new(tests: &BTreeSet<TestId>, record: &'a Record) -> Self {
    let known: Vec<u64> = tests
      .iter()
      .filter_map(|test| record.entry(test))
      .map(|entry| entry.millis.into())
      .collect();
    let count = known.len() as u64;
    let average = known.iter().sum::<u64>().checked_div(count);

    Self {
      record,
      average: average.unwrap_or(UNKNOWN_MILLIS),
    }
  }

  /// A test takes at least one millisecond, so many fast tests still count.
  fn of(&self, test: &TestId) -> u64 {
    let entry = self.record.entry(test);
    entry
      .map_or(self.average, |entry| entry.millis.into())
      .max(1)
  }
}

/// Puts the tests that must stay together into one group. Every other test
/// is a group of its own.
fn groups(
  tests: &BTreeSet<TestId>,
  times: &Times<'_>,
  together: &[Patterns],
) -> Vec<Chunk> {
  let mut joined: BTreeMap<usize, Chunk> = BTreeMap::new();
  let mut groups = Vec::new();

  for test in tests {
    let name = test.to_string();
    let rule = together.iter().position(|rule| rule.match_name(&name));
    let mut single = Chunk::default();
    let group = match rule {
      Some(rule) => joined.entry(rule).or_default(),
      None => &mut single,
    };

    group.millis += times.of(test);
    group.tests.insert(test.clone());

    if rule.is_none() {
      groups.push(single);
    }
  }

  groups.extend(joined.into_values());
  groups
}

#[cfg(test)]
#[path = "chunk_tests.rs"]
mod tests;
