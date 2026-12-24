//! What is known about each test: the functions that it ran when it last
//! passed, with the digest that each of them had.
//!
//! Each test has an entry of its own. A run replaces the entries of the tests
//! that it ran and keeps the others, because none of their code changed.

mod entry;
mod interner;
mod stored;
mod test_id;
mod trace;

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::rc::Rc;

use anyhow::Result;

pub use entry::{Entry, Passed};
pub use interner::{Interner, Version, VersionId};
pub use test_id::{TestId, WHOLE_PROGRAM};
pub use trace::Trace;

use crate::fingerprint::{Digest, Index};
use crate::project::{Environment, Files, Readable, Settings};
use crate::storage;
use stored::Stored;

/// The record of all tests of one build.
#[derive(Debug, Default)]
pub struct Record {
  /// The compiler and the settings that the entries belong to.
  pub environment: Environment,
  /// The functions that the entries refer to.
  pub versions: Interner,
  /// The digests of the uncounted code at the last run, to explain a change.
  pub silent: BTreeMap<String, Digest>,
  /// The source files of the last build.
  pub sources: HashSet<String>,
  /// The digest of the project when every test had passed.
  pub settled: Option<Digest>,
  tests: BTreeMap<TestId, Entry>,
}

/// The state of the project that a run belongs to.
#[derive(Clone, Copy)]
pub struct Snapshot<'a> {
  /// The compiler and the build settings.
  pub environment: &'a Environment,
  /// The compiled functions.
  pub index: &'a Index,
  /// The files of the project.
  pub files: &'a Files,
  /// The source files of the workspace crates.
  pub sources: &'a HashSet<String>,
  /// The settings of the project.
  pub settings: &'a Settings,
}

impl Snapshot<'_> {
  /// The files that each test can read while it runs.
  pub fn readable(&self) -> Readable<'_> {
    Readable::new(self.files, self.settings, self.sources)
  }
}

impl Record {
  /// Reads a record. A missing file gives an empty record.
  ///
  /// # Errors
  ///
  /// Returns an error when the file is damaged.
  pub fn read(path: &Path) -> Result<Self> {
    if !path.exists() {
      return Ok(Self::default());
    }

    storage::read::<Stored>(path)?.unpack()
  }

  /// Writes the record.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be written.
  pub fn write(&self, path: &Path) -> Result<()> {
    storage::write(path, &Stored::pack(self))
  }

  /// The entry of a test.
  pub fn entry(&self, test: &TestId) -> Option<&Entry> {
    self.tests.get(test)
  }

  /// The number of tests with an entry.
  pub fn len(&self) -> usize {
    self.tests.len()
  }

  /// Whether no test has an entry.
  pub fn is_empty(&self) -> bool {
    self.tests.is_empty()
  }

  /// Takes over the results of a run. `known` holds every test of the
  /// project, so the entries of deleted tests are dropped.
  pub fn update(
    &mut self,
    snapshot: Snapshot<'_>,
    known: &BTreeSet<TestId>,
    traces: Vec<Trace>,
  ) {
    // Entries from another environment do not count.
    if self.environment != *snapshot.environment {
      *self = Self::default();
      self.environment = snapshot.environment.clone();
    }

    let readable = snapshot.readable();

    for trace in traces {
      let files = readable.by(&trace.test.to_string());
      let entry = self.entry_from(snapshot.index, files, &trace);
      self.tests.insert(trace.test, entry);
    }

    // Drop the deleted tests.
    self.tests.retain(|test, _| known.contains(test));
    self.silent.clone_from(snapshot.index.silent());
    self.sources.clone_from(snapshot.sources);
    self.settled = None;
  }

  fn entry_from(
    &mut self,
    index: &Index,
    files: Rc<Files>,
    trace: &Trace,
  ) -> Entry {
    let ids: Option<Vec<_>> = trace
      .functions
      .iter()
      .map(|it| index.by_reference(*it))
      .collect();

    // A function that is not in the build has no digest to compare.
    let Some(ids) = ids.filter(|_| trace.passed) else {
      return Entry::failed(trace.millis);
    };

    // Store the version that each function has now.
    let functions: BTreeSet<_> = ids
      .into_iter()
      .map(|id| self.versions.insert(Version::of(index.function(id))))
      .collect();

    Entry {
      millis: trace.millis,
      passed: Some(Passed {
        functions: functions.into_iter().collect(),
        files,
        startup: index.startup(),
      }),
    }
  }
}

#[cfg(test)]
#[path = "record_tests.rs"]
mod tests;
