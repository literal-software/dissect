//! The decisions as JSON.

use serde::Serialize;

use super::Words;
use crate::select::Selection;

/// The decisions for all tests.
#[derive(Debug, Serialize)]
pub(crate) struct Decisions {
  /// The number of tests that run.
  pub selected: usize,
  /// The number of tests.
  pub total: usize,
  /// One entry for each test.
  pub tests: Vec<TestDecision>,
}

/// The decision for one test.
#[derive(Debug, Serialize)]
pub(crate) struct TestDecision {
  /// The test program.
  pub program: String,
  /// The path of the test inside the program.
  pub name: String,
  /// Whether the test runs.
  pub selected: bool,
  /// Why the test runs.
  pub reasons: Vec<String>,
}

impl Decisions {
  /// Describes a selection.
  pub fn new(selection: &Selection, words: Words<'_>) -> Self {
    let decisions = selection.decisions.iter();
    let tests: Vec<_> = decisions
      .map(|decision| TestDecision {
        program: decision.test.program.clone(),
        name: decision.test.name.clone(),
        selected: decision.is_selected(),
        reasons: decision.reasons.iter().map(|it| words.reason(it)).collect(),
      })
      .collect();

    Self {
      selected: tests.iter().filter(|test| test.selected).count(),
      total: tests.len(),
      tests,
    }
  }
}
