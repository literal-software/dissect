//! The tests that ran a function or that can read a file.

use std::collections::BTreeSet;
use std::fmt::Write;

use serde::Serialize;

use super::count;
use crate::record::{Record, TestId};

/// The functions and the files that match a name, with their tests.
#[derive(Debug, Serialize)]
pub(crate) struct Lookup<'a> {
  /// The number of tests in the record.
  pub total: usize,
  /// The number of tests that failed in their last run. The record does not
  /// have their functions.
  pub failed: usize,
  /// The functions that match, by their readable path.
  pub functions: Vec<Found<'a>>,
  /// The file that matches, if one does.
  pub files: Vec<Found<'a>>,
  #[serde(skip)]
  query: &'a str,
  /// Whether the name is a file that the compiler read.
  #[serde(skip)]
  is_compiled: bool,
}

/// A function or a file with its tests.
#[derive(Debug, Serialize)]
pub(crate) struct Found<'a> {
  /// The readable path of the function, or the path of the file.
  pub name: &'a str,
  /// The tests, in the order of their names.
  pub tests: BTreeSet<&'a TestId>,
}

impl<'a> Lookup<'a> {
  /// Finds the functions in the record. `path` is the name as a path in the
  /// workspace, and `readers` holds the tests of the file with this path.
  pub fn new(
    record: &'a Record,
    query: &'a str,
    path: &'a str,
    readers: Option<BTreeSet<&'a TestId>>,
  ) -> Self {
    let functions = record.tests_by_function(query).into_iter();
    let files = readers.into_iter();

    Self {
      total: record.len(),
      failed: record.len() - record.passed().count(),
      functions: functions
        .map(|(name, tests)| Found { name, tests })
        .collect(),
      files: files.map(|tests| Found { name: path, tests }).collect(),
      query,
      is_compiled: record.compiled.contains(path),
    }
  }

  /// The answer for a terminal.
  pub fn text(&self) -> String {
    if self.total == 0 {
      return "No record exists yet. `cargo dissect run` makes one\n"
        .to_owned();
    }

    let mut text = String::new();

    for found in self.found() {
      found.add_to(&mut text);
    }

    let _ = writeln!(text, "{}", self.headline());

    if self.failed > 0 {
      let _ = writeln!(text, "{}", self.without_functions());
    }

    text
  }

  fn found(&self) -> impl Iterator<Item = &Found<'a>> {
    self.functions.iter().chain(&self.files)
  }

  fn headline(&self) -> String {
    let query = self.query;

    if self.found().next().is_some() {
      return self.counts();
    }

    if self.is_compiled {
      return format!("{query} is compiled. Give the name of a function in it");
    }

    format!("No recorded function or file matches `{query}`")
  }

  /// The numbers of functions, files and different tests.
  fn counts(&self) -> String {
    let tests: BTreeSet<_> = self.found().flat_map(|it| &it.tests).collect();
    let parts = [
      (self.functions.len(), "function"),
      (self.files.len(), "file"),
    ];
    let parts = parts.into_iter().filter(|(number, _)| *number > 0);
    let mut parts: Vec<_> =
      parts.map(|(number, noun)| count(number, noun)).collect();

    parts.push(count(tests.len(), "test"));
    parts.join(", ")
  }

  fn without_functions(&self) -> String {
    let tests = count(self.failed, "test");

    if self.failed == 1 {
      format!("{tests} has no record, because it failed")
    } else {
      format!("{tests} have no record, because they failed")
    }
  }
}

impl Found<'_> {
  fn add_to(&self, text: &mut String) {
    let _ = writeln!(text, "{}", self.name);

    // The record can hold a file that no code names.
    if self.tests.is_empty() {
      text.push_str("  no test\n");
    }

    for test in &self.tests {
      let _ = writeln!(text, "  {test}");
    }
  }
}

#[cfg(test)]
#[path = "tests/lookup.rs"]
mod tests;
