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
  filter_match: FilterMatch,
}

#[derive(Deserialize)]
struct FilterMatch {
  status: String,
}

impl Listing {
  /// The tests in the list. Those that nextest would run are active.
  pub fn tests(&self) -> Tests {
    let mut tests = Tests::default();

    for (program, suite) in &self.rust_suites {
      for (name, case) in &suite.testcases {
        let test = TestId::new(program, name);

        if case.filter_match.status == "matches" {
          tests.active.insert(test.clone());
        }

        tests.all.insert(test);
      }
    }

    tests
  }
}

#[cfg(test)]
#[path = "tests/listing.rs"]
mod tests;
