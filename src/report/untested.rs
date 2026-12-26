//! The functions that no recorded test ran, for people and for scripts.

use std::fmt::Write;

use serde::Serialize;

use super::count;
use crate::coverage::{Covered, Untested};

/// The functions that no recorded test ran, as JSON.
#[derive(Debug, Serialize)]
pub(crate) struct UntestedList {
  /// The number of functions that no recorded test ran.
  pub untested: usize,
  /// The number of functions.
  pub total: usize,
  /// The functions that changed since a test ran them. They count as run.
  pub changed_since_run: usize,
  /// The functions with `// dissect: ignore` that no recorded test ran. The
  /// other numbers do not have them.
  pub ignored: usize,
  /// The tests that passed when they last ran.
  pub recorded_tests: usize,
  /// The tests that failed when they last ran.
  pub failed_tests: usize,
  /// The tests without a result.
  pub new_tests: usize,
  /// One entry for each function that no recorded test ran.
  pub functions: Vec<UntestedFunction>,
}

/// One function that no recorded test ran.
#[derive(Debug, Serialize)]
pub(crate) struct UntestedFunction {
  /// The path of the function.
  pub path: String,
  /// The source file, when the build has line tables.
  pub file: Option<String>,
  /// The line where the function starts.
  pub line: Option<u32>,
}

impl UntestedList {
  /// Describes the functions.
  pub fn new(untested: &Untested) -> Self {
    Self {
      untested: untested.functions.len(),
      total: untested.total,
      changed_since_run: untested.older,
      ignored: untested.ignored,
      recorded_tests: untested.recorded_tests,
      failed_tests: untested.failed_tests,
      new_tests: untested.new_tests,
      functions: untested.functions.iter().map(entry).collect(),
    }
  }
}

fn entry(function: &Covered) -> UntestedFunction {
  let source = function.source.as_ref();

  UntestedFunction {
    path: function.path.clone(),
    file: source.map(|it| it.file.clone()),
    line: source.map(|it| it.line),
  }
}

/// The functions by file, then the numbers and what they are made from.
pub(crate) fn untested(untested: &Untested) -> String {
  if *untested == Untested::default() {
    return "No test has a record. `cargo dissect run` makes one\n".to_owned();
  }

  let mut text = String::new();
  let same_file = |a: &Covered, b: &Covered| file(a) == file(b);

  for functions in untested.functions.chunk_by(same_file) {
    add_file(&mut text, functions);
  }

  text.push_str(&headline(untested));
  text.push('\n');
  add_facts(&mut text, untested);
  text
}

fn file(function: &Covered) -> Option<&str> {
  function.source.as_ref().map(|it| it.file.as_str())
}

/// The functions of one file. A build without line tables has no files.
fn add_file(text: &mut String, functions: &[Covered]) {
  let lines = functions.iter().filter_map(|it| it.source.as_ref());
  let width = lines.map(|it| it.line.to_string().len()).max();

  if let Some(file) = functions.first().and_then(file) {
    let _ = writeln!(text, "{file}");
  }

  for function in functions {
    match (&function.source, width) {
      (Some(source), Some(width)) => {
        let _ = writeln!(text, "  {:>width$}  {}", source.line, function.path);
      }
      _ => {
        let _ = writeln!(text, "{}", function.path);
      }
    }
  }

  text.push('\n');
}

fn headline(untested: &Untested) -> String {
  let total = count(untested.total, "function");

  match untested.functions.len() {
    _ if untested.total == 0 => "No function matches".to_owned(),
    0 => format!("0 of {total} ran in no recorded test"),
    found => {
      let found = count(found, "function");
      let (found, _) = found.split_once(' ').unwrap_or_default();
      format!("{found} of {total} ran in no recorded test")
    }
  }
}

/// The facts that a reader needs to judge the numbers.
fn add_facts(text: &mut String, untested: &Untested) {
  let facts = [
    (
      "counted as run, but changed since then",
      untested.older,
      "function",
    ),
    (
      "not listed, because of `// dissect: ignore`",
      untested.ignored,
      "function",
    ),
    (
      "failed last time, so not in the record",
      untested.failed_tests,
      "test",
    ),
    (
      "no result yet, so not in the record",
      untested.new_tests,
      "test",
    ),
  ];

  for (fact, number, noun) in facts {
    if number > 0 {
      let _ = writeln!(text, "  {fact}: {}", count(number, noun));
    }
  }
}

#[cfg(test)]
#[path = "tests/untested.rs"]
mod tests;
