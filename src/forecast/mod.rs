//! Estimates before a build how many tests a change affects.
//!
//! The exact selection needs the compiled code. The number of machines must
//! be known earlier, so this module compares whole files: a test counts when
//! it ran a function from a changed file. The estimate decides only how many
//! machines start. Each of them then selects its tests exactly.

mod places;
mod unknown;

use std::collections::HashSet;

use places::Places;
pub(crate) use unknown::count_tests;

use crate::fingerprint::Digest;
use crate::project::{Environment, Files, Readable};
use crate::record::{Entry, Record, TestId};

/// The state of the project before a build.
pub(crate) struct Present<'a> {
  /// The compiler and the build settings.
  pub environment: &'a Environment,
  /// The packages from outside the workspace.
  pub dependencies: Digest,
  /// The files of the project.
  pub files: &'a Files,
  /// The files that each test can read.
  pub readable: Readable<'a>,
  /// The first source file of each crate, with the name of the crate.
  pub crates: &'a [(String, String)],
}

/// What a run probably has to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Forecast {
  /// The number of affected tests.
  pub tests: usize,
  /// The time to compile the test programs and to run these tests, added up
  /// from the record, in milliseconds.
  pub millis: u64,
}

/// The time to compile the test programs of one shard, when no record has it.
const COMPILE_MILLIS: u64 = 30_000;

impl Forecast {
  /// The estimate for a shard without a record.
  pub fn unknown(tests: usize) -> Self {
    Self {
      tests,
      millis: COMPILE_MILLIS,
    }
  }

  /// Every test of a record.
  pub fn everything(record: &Record) -> Self {
    Self::of(record, record.entries().map(|(_, entry)| entry))
  }

  /// The tests that the difference between a record and the present state
  /// probably affects.
  pub fn between(record: &Record, present: &Present<'_>) -> Self {
    let is_other_build = record.environment != *present.environment
      || record.dependencies != Some(present.dependencies);

    // Any function can be different then.
    if is_other_build {
      return Self::everything(record);
    }

    let affected = Affected::new(record, present);
    let entries = record.entries();
    Self::of(
      record,
      entries
        .filter(|(test, entry)| affected.contains(test, entry))
        .map(|(_, entry)| entry),
    )
  }

  fn of<'a>(record: &Record, entries: impl Iterator<Item = &'a Entry>) -> Self {
    let compile = match record.compile_millis {
      0 => COMPILE_MILLIS,
      millis => millis,
    };
    let start = Self {
      tests: 0,
      millis: compile,
    };

    entries.fold(start, |sum, entry| Self {
      tests: sum.tests + 1,
      millis: sum.millis + u64::from(entry.millis),
    })
  }
}

/// The parts of a record that a change concerns.
struct Affected<'a> {
  present: &'a Present<'a>,
  /// The source file of each version, where the name shows it.
  files: Vec<Option<&'a str>>,
  changed: HashSet<String>,
}

impl<'a> Affected<'a> {
  fn new(record: &'a Record, present: &'a Present<'a>) -> Self {
    let compiled = &record.compiled;
    let now = present.files.only(|it| compiled.contains(it));
    let places = Places::new(present.crates, compiled.paths());
    let versions = record.versions.all().iter();

    Self {
      present,
      files: versions.map(|it| places.file_of(&it.readable)).collect(),
      changed: compiled.changes(&now).into_iter().collect(),
    }
  }

  fn contains(&self, test: &TestId, entry: &Entry) -> bool {
    let Some(passed) = &entry.passed else {
      return true;
    };

    let ran: HashSet<_> = passed
      .functions
      .iter()
      .filter_map(|it| self.files[*it as usize])
      .collect();

    if ran.iter().any(|it| self.changed.contains(*it)) {
      return true;
    }

    // The files that the test reads while it runs.
    let readable = &self.present.readable;
    let files = passed.files.changes(&readable.by(&test.to_string()));
    let ran: Vec<_> = ran.into_iter().collect();
    files.iter().any(|it| readable.counts(it, test, &ran))
  }
}

#[cfg(test)]
#[path = "tests/forecast.rs"]
mod tests;
