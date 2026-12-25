//! The form in which a record is written to a file.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Display, Formatter};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use anyhow::{Context, Error, Result, ensure};
use serde::{Deserialize, Serialize};

use super::{Entry, Interner, Passed, Record, TestId, Version};
use crate::fingerprint::Digest;
use crate::project::{Environment, Files};
use crate::storage::{self, Damaged};

/// Raise it when the layout of this type changes.
const FORMAT: u32 = 3;

/// The layout without the last value, the time of the compiler.
const WITHOUT_TIME: u32 = 2;

/// The mark of an error about a file of a newer version of this program.
#[derive(Debug)]
struct Newer(PathBuf);

impl Display for Newer {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    let path = self.0.display();
    write!(formatter, "{path} is from a newer version of cargo-dissect")
  }
}

/// Reads a record. A file of an older version that is not supported gives an
/// empty one.
pub(super) fn read(path: &Path) -> Result<Record> {
  // The format is the first value in each version.
  let record = match storage::read::<u32>(path)? {
    FORMAT => storage::read::<Stored>(path)?.unpack(),
    WITHOUT_TIME => storage::read::<Content>(path)?.unpack(),
    0..WITHOUT_TIME => Ok(Record::default()),
    _ => return Err(Error::msg(Newer(path.to_owned()))),
  };

  record.with_context(|| Damaged(path.to_owned()))
}

/// Whether the file was read, but this program cannot use its content.
pub(super) fn is_unusable(error: &Error) -> bool {
  error.is::<Damaged>() || error.is::<Newer>()
}

/// Writes a record.
pub(super) fn write(path: &Path, record: &Record) -> Result<()> {
  let stored = Stored {
    content: Content::pack(record),
    compile_millis: record.compile_millis,
  };
  storage::write(path, &stored)
}

/// The layout of a file.
#[derive(Serialize, Deserialize)]
struct Stored {
  content: Content,
  compile_millis: u64,
}

impl Stored {
  fn unpack(self) -> Result<Record> {
    Ok(Record {
      compile_millis: self.compile_millis,
      ..self.content.unpack()?
    })
  }
}

/// A record without repeated content.
#[derive(Serialize, Deserialize)]
struct Content {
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

impl Content {
  /// Drops the versions that no entry uses and numbers the rest again.
  fn pack(record: &Record) -> Self {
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
  fn unpack(self) -> Result<Record> {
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
      compile_millis: 0,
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
      "a function has no version"
    );

    Ok(Passed {
      functions,
      files: files.context("a set of files is missing")?.clone(),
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

#[cfg(test)]
#[path = "tests/stored.rs"]
mod tests;
