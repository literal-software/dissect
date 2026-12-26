//! The functions that no recorded test ran, and what the answer is made from.

use std::collections::HashSet;

use super::functions::{Covered, functions};
use super::instances::instances;
use super::product::Product;
use super::ran::{Coverage, Ran};
use crate::execute::Tests;
use crate::fingerprint::Index;
use crate::project::TestCode;
use crate::record::Record;

/// What the answer is made from.
#[derive(Clone, Copy)]
pub(crate) struct Inputs<'a> {
  /// The functions that the tests ran.
  pub record: &'a Record,
  /// The functions of the build.
  pub index: &'a Index,
  /// The tests of the build.
  pub tests: &'a Tests,
  /// The source code of the tests.
  pub test_code: &'a TestCode,
  /// The path of the target folder in the workspace.
  pub target_folder: &'a str,
  /// The names of the crates that the compiler runs.
  pub macro_crates: &'a HashSet<String>,
}

/// The functions that no recorded test ran.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Untested {
  /// The functions, by file, line and path.
  pub functions: Vec<Covered>,
  /// The number of functions that count.
  pub total: usize,
  /// The functions that a test ran only before their code changed. They count
  /// as run.
  pub older: usize,
  /// The functions with `// dissect: ignore` that no test ran. They do not
  /// count.
  pub ignored: usize,
  /// The tests that passed when they last ran.
  pub recorded_tests: usize,
  /// The tests that failed when they last ran. The record does not have their
  /// functions.
  pub failed_tests: usize,
  /// The tests without a result.
  pub new_tests: usize,
}

impl Untested {
  /// Compares the build with the record. `limit` leaves only the functions
  /// whose path or file contains the text.
  pub fn find(inputs: Inputs<'_>, limit: Option<&str>) -> Self {
    let tests = &inputs.tests.all;
    let ran = Ran::read(inputs.record, tests);
    let product = Product::new(inputs.test_code, inputs.target_folder, tests);
    let instances = instances(inputs.index, inputs.macro_crates);
    let instances = instances.filter(|it| product.contains(it));

    let mut untested = Self::default();
    untested.count_tests(inputs);

    for function in functions(instances, &ran) {
      if limit.is_none_or(|text| function.matches(text)) {
        untested.add(function);
      }
    }

    untested
  }

  fn count_tests(&mut self, inputs: Inputs<'_>) {
    for test in &inputs.tests.active {
      match inputs.record.entry(test).map(|it| it.passed.is_some()) {
        Some(true) => self.recorded_tests += 1,
        Some(false) => self.failed_tests += 1,
        None => self.new_tests += 1,
      }
    }
  }

  fn add(&mut self, function: Covered) {
    if function.ignored && function.coverage == Coverage::Never {
      self.ignored += 1;
      return;
    }

    self.total += 1;

    match function.coverage {
      Coverage::Never => self.functions.push(function),
      Coverage::Older => self.older += 1,
      Coverage::Present => {}
    }
  }
}

impl Covered {
  /// Whether the path or the file contains the text.
  fn matches(&self, text: &str) -> bool {
    let source = self.source.as_ref();
    self.path.contains(text) || source.is_some_and(|it| it.file.contains(text))
  }
}

#[cfg(test)]
#[path = "tests/untested.rs"]
mod tests;
