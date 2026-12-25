//! The form in which a record is written to a file.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::rc::Rc;

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

use super::{Entry, Interner, Passed, Record, TestId, Version};
use crate::fingerprint::Digest;
use crate::project::{Environment, Files};
use crate::storage;

/// Raise it when the layout of this type changes.
const FORMAT: u32 = 2;

/// A record without repeated content.
#[derive(Serialize, Deserialize)]
pub(super) struct Stored {
  format: u32,
  environment: Environment,
  versions: Vec<Version>,
  silent: BTreeMap<String, Digest>,
  sources: BTreeSet<String>,
  settled: Option<Digest>,
  compiled: Files,
  dependencies: Option<Digest>,
  /// Each different set of files. Most tests share one.
  file_sets: Vec<Files>,
  tests: Vec<StoredEntry>,
}

#[derive(Serialize, Deserialize)]
struct StoredEntry {
  test: TestId,
  millis: u32,
  passed: Option<StoredPassed>,
}

#[derive(Serialize, Deserialize)]
struct StoredPassed {
  /// The distance of each number from the one before it. Small numbers take
  /// one byte.
  steps: Vec<u32>,
  files: u32,
  startup: Digest,
}

impl Stored {
  /// Whether this version of the program can read the file. The format is the
  /// first value in it.
  pub fn is_readable(path: &Path) -> Result<bool> {
    Ok(storage::read::<u32>(path)? == FORMAT)
  }

  /// Drops the versions that no entry uses and numbers the rest again.
  pub fn pack(record: &Record) -> Self {
    let mut versions = Interner::default();
    let mut file_sets = Vec::new();

    // Number the versions and the file sets in the order of their use.
    let tests = record
      .tests
      .iter()
      .map(|(test, entry)| StoredEntry {
        test: test.clone(),
        millis: entry.millis,
        passed: entry.passed.as_ref().map(|passed| {
          let mut numbers: Vec<_> = passed
            .functions
            .iter()
            .map(|it| versions.insert(record.versions.get(*it).clone()))
            .collect();
          numbers.sort_unstable();

          StoredPassed {
            steps: steps(&numbers),
            files: position(&mut file_sets, &passed.files),
            startup: passed.startup,
          }
        }),
      })
      .collect();

    Self {
      format: FORMAT,
      environment: record.environment.clone(),
      versions: versions.all().to_vec(),
      silent: record.silent.clone(),
      sources: record.sources.iter().cloned().collect(),
      settled: record.settled,
      compiled: record.compiled.clone(),
      dependencies: record.dependencies,
      file_sets: file_sets.iter().map(|it| Files::clone(it)).collect(),
      tests,
    }
  }

  /// Turns the stored form into a record.
  pub fn unpack(self) -> Result<Record> {
    let versions = Interner::from(self.versions);
    let file_sets: Vec<_> = self.file_sets.into_iter().map(Rc::new).collect();
    let mut tests = BTreeMap::new();

    // Look up the numbers of each entry.
    for stored in self.tests {
      let passed = stored
        .passed
        .map(|passed| passed.unpack(&file_sets, versions.all().len()))
        .transpose()?;
      tests.insert(
        stored.test,
        Entry {
          millis: stored.millis,
          passed,
        },
      );
    }

    Ok(Record {
      environment: self.environment,
      versions,
      silent: self.silent,
      sources: self.sources.into_iter().collect(),
      settled: self.settled,
      compiled: self.compiled,
      dependencies: self.dependencies,
      tests,
    })
  }
}

impl StoredPassed {
  fn unpack(self, file_sets: &[Rc<Files>], versions: usize) -> Result<Passed> {
    let files = file_sets.get(self.files as usize);
    let functions = numbers(&self.steps);
    let last = functions.last().copied().unwrap_or_default() as usize;
    ensure!(
      functions.is_empty() || last < versions,
      "the record is damaged"
    );

    Ok(Passed {
      functions,
      files: files.context("the record is damaged")?.clone(),
      startup: self.startup,
    })
  }
}

fn steps(numbers: &[u32]) -> Vec<u32> {
  let before = std::iter::once(0).chain(numbers.iter().copied());
  numbers
    .iter()
    .zip(before)
    .map(|(number, before)| number - before)
    .collect()
}

fn numbers(steps: &[u32]) -> Vec<u32> {
  let add = |sum: &mut u32, step: &u32| {
    *sum = sum.saturating_add(*step);
    Some(*sum)
  };
  steps.iter().scan(0, add).collect()
}

/// The position of the set in the list. A new set goes to the end.
fn position(sets: &mut Vec<Rc<Files>>, files: &Rc<Files>) -> u32 {
  let is_same = |known| Rc::ptr_eq(known, files) || known == files;
  let found = sets.iter().position(is_same);
  let position = found.unwrap_or_else(|| {
    sets.push(Rc::clone(files));
    sets.len() - 1
  });

  u32::try_from(position).expect("a record has few sets of files")
}
