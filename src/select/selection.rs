//! The decisions for all tests of a project.

use std::collections::BTreeSet;

use super::{Changes, Decision, Reason};
use crate::project::Readable;
use crate::record::{Passed, Record, Snapshot, TestId};

/// The decisions for all tests.
pub(crate) struct Selection {
  /// One decision for each test, in the order of their names.
  pub decisions: Vec<Decision>,
}

impl Selection {
  /// Selects every test.
  pub fn everything(tests: &BTreeSet<TestId>) -> Self {
    Self::same_for_all(tests, &Reason::Forced)
  }

  /// Selects the tests that the difference between the record and the build
  /// affects.
  pub fn between(
    record: &Record,
    snapshot: Snapshot<'_>,
    tests: &BTreeSet<TestId>,
  ) -> Self {
    let changed = record.environment.changes(snapshot.environment);

    if !record.is_empty() && !changed.is_empty() {
      let names = changed.into_iter().map(str::to_owned).collect();
      return Self::same_for_all(tests, &Reason::Environment(names));
    }

    let changes = Changes::between(record, snapshot);
    let readable = snapshot.readable();
    let decide = |test: &TestId| Decision {
      test: test.clone(),
      reasons: reasons(record, snapshot, &changes, &readable, test),
    };

    Self {
      decisions: tests.iter().map(decide).collect(),
    }
  }

  /// The tests that run.
  pub fn selected(&self) -> BTreeSet<TestId> {
    let selected = self.decisions.iter().filter(|it| it.is_selected());
    selected.map(|it| it.test.clone()).collect()
  }

  fn same_for_all(tests: &BTreeSet<TestId>, reason: &Reason) -> Self {
    let decide = |test: &TestId| Decision {
      test: test.clone(),
      reasons: vec![reason.clone()],
    };

    Self {
      decisions: tests.iter().map(decide).collect(),
    }
  }
}

fn reasons(
  record: &Record,
  snapshot: Snapshot<'_>,
  changes: &Changes,
  readable: &Readable<'_>,
  test: &TestId,
) -> Vec<Reason> {
  let Some(entry) = record.entry(test) else {
    return vec![Reason::New];
  };

  let Some(passed) = &entry.passed else {
    return vec![Reason::Failed];
  };

  let mut reasons = changed_functions(changes, passed);
  let files = passed.files.changes(&readable.by(&test.to_string()));

  if !files.is_empty() {
    let ran = source_files(record, snapshot, passed);
    let counted = files.into_iter();
    let counted = counted.filter(|path| readable.counts(path, test, &ran));
    reasons.extend(counted.map(Reason::File));
  }

  if passed.startup != snapshot.index.startup() {
    reasons.push(Reason::Startup);
  }

  reasons
}

/// The source files of the functions that the test ran.
fn source_files<'a>(
  record: &Record,
  snapshot: Snapshot<'a>,
  passed: &Passed,
) -> Vec<&'a str> {
  let functions = passed.functions.iter();
  let mut files: Vec<_> = functions
    .map(|it| record.versions.get(*it))
    .filter_map(|it| snapshot.index.by_name(&it.name)?.source.as_ref())
    .map(|source| source.file.as_str())
    .collect();

  files.sort_unstable();
  files.dedup();
  files
}

fn changed_functions(changes: &Changes, passed: &Passed) -> Vec<Reason> {
  passed
    .functions
    .iter()
    .filter_map(|it| Some(Reason::Function(*it, changes.cause(*it)?)))
    .collect()
}

#[cfg(test)]
#[path = "tests/selection.rs"]
mod tests;
