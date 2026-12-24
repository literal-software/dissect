//! Reads the list of tests that nextest writes as JSON.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::execute::runner::Tests;
use crate::record::TestId;

/// The part of nextest's list that matters here.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(super) struct Listing {
  rust_suites: BTreeMap<String, Suite>,
}

#[derive(Deserialize)]
struct Suite {
  testcases: BTreeMap<String, TestCase>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct TestCase {
  ignored: bool,
  filter_match: FilterMatch,
}

#[derive(Deserialize)]
struct FilterMatch {
  status: String,
  reason: Option<String>,
}

impl Listing {
  /// The tests in the list.
  pub fn tests(&self, include_ignored: bool) -> Tests {
    let mut tests = Tests::default();

    for (program, suite) in &self.rust_suites {
      for (name, case) in &suite.testcases {
        let test = TestId::new(program, name);

        if case.is_active(include_ignored) {
          tests.active.insert(test.clone());
        }

        tests.all.insert(test);
      }
    }

    tests
  }
}

impl TestCase {
  /// Whether nextest would run the test. The list has no option for ignored
  /// tests, so it reports them as filtered out for that reason.
  fn is_active(&self, include_ignored: bool) -> bool {
    let only_ignored = self.filter_match.reason.as_deref() == Some("ignored");
    let matches = self.filter_match.status == "matches" || only_ignored;
    matches && (include_ignored || !self.ignored)
  }
}

#[cfg(test)]
#[path = "tests/listing.rs"]
mod tests;
