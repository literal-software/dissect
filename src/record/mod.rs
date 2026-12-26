//! What is known about each test: the functions that it ran when it last
//! passed, with the digest that each of them had.
//!
//! Each test has an entry of its own. A run replaces the entries of the tests
//! that it ran and keeps the others, because none of their code changed.

mod entry;
mod interner;
mod snapshot;
mod stored;
mod test_id;
mod trace;

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::rc::Rc;

use anyhow::Result;

pub(crate) use entry::{Entry, Passed};
pub(crate) use interner::{Interner, Version, VersionId};
pub(crate) use snapshot::Snapshot;
pub(crate) use test_id::TestId;
pub(crate) use trace::Trace;

use crate::fingerprint::{Digest, Index};
use crate::project::{Environment, Files};

/// The record of all tests of one build.
#[derive(Debug, Default)]
pub(crate) struct Record {
  /// The compiler and the settings that the entries belong to.
  pub environment: Environment,
  /// The functions that the entries refer to.
  pub versions: Interner,
  /// The digests of the uncounted code at the last run, to explain a change.
  pub silent: BTreeMap<String, Digest>,
  /// The source files of the last build.
  pub sources: HashSet<String>,
  /// The files that the compiler read for the last build.
  pub compiled: Files,
  /// The packages from outside the workspace at the last run.
  pub dependencies: Option<Digest>,
  /// The digest of the project when every test had passed.
  pub settled: Option<Digest>,
  /// How long the compiler worked on the test programs, in milliseconds. It is
  /// 0 when this is unknown.
  pub compile_millis: u64,
  tests: BTreeMap<TestId, Entry>,
}

impl Record {
  /// Reads a record. A missing file gives an empty record. A file that is
  /// damaged or from another version does too, because a record without an
  /// entry can only select more tests.
  ///
  /// # Errors
  ///
  /// Returns an error when the file exists and cannot be read.
  pub fn read(path: &Path) -> Result<Self> {
    if !path.exists() {
      return Ok(Self::default());
    }

    match stored::read(path) {
      Err(error) if stored::is_unusable(&error) => {
        eprintln!("warning: {error}. Every test without a new result runs.");
        Ok(Self::default())
      }
      result => result,
    }
  }

  /// Writes the record.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be written.
  pub fn write(&self, path: &Path) -> Result<()> {
    stored::write(path, self)
  }

  /// The entry of a test.
  pub fn entry(&self, test: &TestId) -> Option<&Entry> {
    self.tests.get(test)
  }

  /// Every test with its entry.
  pub fn entries(&self) -> impl Iterator<Item = (&TestId, &Entry)> {
    self.tests.iter()
  }

  /// Every test that passed in its last run, with what it used.
  pub fn passed(&self) -> impl Iterator<Item = (&TestId, &Passed)> {
    let entries = self.tests.iter();
    entries.filter_map(|(test, it)| Some((test, it.passed.as_ref()?)))
  }

  /// The readable paths of the functions that a test ran. Several functions,
  /// such as the methods of two similar `impl` blocks, can share a path.
  pub fn functions_of(&self, passed: &Passed) -> BTreeSet<&str> {
    let functions = passed.functions.iter();
    functions
      .map(|id| self.versions.get(*id).readable.as_str())
      .collect()
  }

  /// The tests that ran each function whose readable path contains the text.
  pub fn tests_by_function(
    &self,
    text: &str,
  ) -> BTreeMap<&str, BTreeSet<&TestId>> {
    let versions = self.versions.all().iter();
    let matches: Vec<_> =
      versions.map(|it| it.readable.contains(text)).collect();
    let mut found: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();

    for (test, passed) in self.passed() {
      for id in &passed.functions {
        if matches[*id as usize] {
          let name = self.versions.get(*id).readable.as_str();
          found.entry(name).or_default().insert(test);
        }
      }
    }

    found
  }

  /// Sets the entry of a test.
  #[cfg(test)]
  pub fn insert(&mut self, test: TestId, entry: Entry) {
    self.tests.insert(test, entry);
  }

  /// The number of tests with an entry.
  pub fn len(&self) -> usize {
    self.tests.len()
  }

  /// Whether no test has an entry.
  pub fn is_empty(&self) -> bool {
    self.tests.is_empty()
  }

  /// Whether a test failed in its last run.
  pub fn has_failure(&self) -> bool {
    self.tests.values().any(|entry| entry.passed.is_none())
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
    self.compiled = snapshot.files.only(|it| snapshot.compiled.contains(it));
    self.dependencies = Some(snapshot.dependencies);
    self.compile_millis = snapshot.compile_millis;
    self.settled = None;
  }

  /// Takes the entries of these tests from another record.
  pub fn adopt<'a>(
    &mut self,
    other: &Self,
    tests: impl Iterator<Item = &'a TestId>,
  ) {
    for test in tests {
      let Some(entry) = other.tests.get(test) else {
        continue;
      };

      // The other record has its own numbers for the functions.
      let mut entry = entry.clone();

      if let Some(passed) = &mut entry.passed {
        for id in &mut passed.functions {
          *id = self.versions.insert(other.versions.get(*id).clone());
        }

        passed.functions.sort_unstable();
      }

      self.tests.insert(test.clone(), entry);
    }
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
#[path = "tests/record.rs"]
mod tests;
