//! The slowest tests, and the functions that select the most tests.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::fmt::Write;

use serde::Serialize;

use super::{NO_RECORD, count, time};
use crate::record::{Record, TestId};

/// The tests and the functions of a record, with the most expensive first.
#[derive(Debug, Serialize)]
pub(crate) struct Ranking<'a> {
  /// The number of tests in the record.
  pub total: usize,
  /// The number of tests that failed in their last run. The record does not
  /// have their functions.
  pub failed: usize,
  /// The time of all tests, added up, in milliseconds.
  pub millis: u64,
  /// The tests, the slowest first.
  pub tests: Vec<Timed<'a>>,
  /// The functions, the one that the most tests ran first.
  pub functions: Vec<Used<'a>>,
}

/// A test with its time.
#[derive(Debug, Serialize)]
pub(crate) struct Timed<'a> {
  /// The test.
  #[serde(flatten)]
  pub test: &'a TestId,
  /// How long its last run took, in milliseconds.
  pub millis: u32,
  /// Whether it passed in this run.
  pub passed: bool,
}

/// A function with what a change to it costs.
#[derive(Debug, Serialize)]
pub(crate) struct Used<'a> {
  /// The readable path.
  pub name: &'a str,
  /// The number of tests that ran it.
  pub tests: usize,
  /// The time of these tests, added up, in milliseconds.
  pub millis: u64,
}

impl<'a> Ranking<'a> {
  /// Sorts the tests and the functions of a record.
  pub fn new(record: &'a Record) -> Self {
    let tests = tests(record);

    Self {
      total: tests.len(),
      failed: tests.iter().filter(|it| !it.passed).count(),
      millis: tests.iter().map(|it| u64::from(it.millis)).sum(),
      tests,
      functions: functions(record),
    }
  }

  /// The first tests and functions, for a terminal.
  pub fn text(&self, top: usize) -> String {
    if self.total == 0 {
      return NO_RECORD.to_owned();
    }

    let noun = self.noun();
    let mut text = format!("Slowest {noun}s\n");
    let tests = self.tests.iter().take(top).map(Timed::row);
    add_rows(&mut text, &tests.collect::<Vec<_>>());
    add_rest(&mut text, self.tests.len(), top, noun);

    if !self.functions.is_empty() {
      let _ = writeln!(text, "Functions that the most {noun}s ran");
      let functions = self.functions.iter().take(top);
      let rows: Vec<_> = functions.map(|it| it.row(noun)).collect();
      add_rows(&mut text, &rows);
      add_rest(&mut text, self.functions.len(), top, "function");
    }

    let total = count(self.total, noun);
    let _ = writeln!(text, "{total}, {} in total", time(self.millis));

    if self.failed > 0 {
      let _ = writeln!(text, "{}", self.without_functions());
    }

    text
  }

  /// What an entry of the record is.
  fn noun(&self) -> &'static str {
    if self.tests.iter().all(|it| it.test.is_whole()) {
      "test program"
    } else {
      "test"
    }
  }

  fn without_functions(&self) -> String {
    let tests = count(self.failed, self.noun());

    if self.failed == 1 {
      format!("{tests} has no recorded functions, because it failed")
    } else {
      format!("{tests} have no recorded functions, because they failed")
    }
  }
}

impl Timed<'_> {
  fn row(&self) -> Row<1> {
    let mark = if self.passed { "" } else { " (failed)" };

    Row {
      numbers: [time(self.millis.into())],
      name: format!("{}{mark}", self.test),
    }
  }
}

impl Used<'_> {
  fn row(&self, noun: &str) -> Row<2> {
    Row {
      numbers: [count(self.tests, noun), time(self.millis)],
      name: self.name.to_owned(),
    }
  }
}

/// The tests, the slowest first. Tests with the same time have the order of
/// their names.
fn tests(record: &Record) -> Vec<Timed<'_>> {
  let entries = record.entries();
  let mut tests: Vec<_> = entries
    .map(|(test, entry)| Timed {
      test,
      millis: entry.millis,
      passed: entry.passed.is_some(),
    })
    .collect();

  tests.sort_by_key(|it| (Reverse(it.millis), it.test));
  tests
}

/// The functions, the one with the most tests first. The time of the tests
/// decides between equal numbers, and then the name.
fn functions(record: &Record) -> Vec<Used<'_>> {
  let mut found: HashMap<&str, Used<'_>> = HashMap::new();

  for (_, entry) in record.entries() {
    let passed = entry.passed.iter();

    for name in passed.flat_map(|it| record.functions_of(it)) {
      let used = found.entry(name).or_insert(Used {
        name,
        tests: 0,
        millis: 0,
      });
      used.tests += 1;
      used.millis += u64::from(entry.millis);
    }
  }

  let mut functions: Vec<_> = found.into_values().collect();
  functions.sort_by_key(|it| (Reverse(it.tests), Reverse(it.millis), it.name));
  functions
}

/// A line of a list: numbers with their units, then a name.
struct Row<const N: usize> {
  numbers: [String; N],
  name: String,
}

/// Adds the lines with the numbers aligned at their right end.
fn add_rows<const N: usize>(text: &mut String, rows: &[Row<N>]) {
  let width = |column: usize| {
    let numbers = rows.iter().map(|it| it.numbers[column].len());
    numbers.max().unwrap_or_default()
  };
  let widths: [usize; N] = std::array::from_fn(width);

  for row in rows {
    for (number, width) in row.numbers.iter().zip(widths) {
      let _ = write!(text, "  {number:>width$}");
    }

    let _ = writeln!(text, "  {}", row.name);
  }
}

/// Counts the lines that the list leaves out.
fn add_rest(text: &mut String, all: usize, top: usize, noun: &str) {
  let rest = all.saturating_sub(top);

  if rest > 0 {
    let _ = writeln!(text, "  and {}", count(rest, &format!("more {noun}")));
  }
}

#[cfg(test)]
#[path = "tests/ranking.rs"]
mod tests;
