//! Which functions the recorded tests ran.

use std::collections::{BTreeSet, HashSet};

use super::path::without_function_arguments;
use crate::fingerprint::{Digest, Function};
use crate::record::{Record, TestId, VersionId};

/// How a function relates to the recorded tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Coverage {
  /// No recorded test ran it.
  Never,
  /// A test ran it before its code changed.
  Older,
  /// A test ran the code that it has now.
  Present,
}

/// The functions in the entries of the tests that passed.
pub(super) struct Ran<'a> {
  versions: HashSet<(&'a str, Digest)>,
  names: HashSet<&'a str>,
  /// The paths without the arguments of generic functions. A test can use
  /// another instance now.
  paths: HashSet<String>,
}

impl<'a> Ran<'a> {
  /// Reads the entries of the tests that still exist.
  pub fn read(record: &'a Record, tests: &BTreeSet<TestId>) -> Self {
    let entries = record.entries().filter(|(test, _)| tests.contains(test));
    let passed = entries.filter_map(|(_, entry)| entry.passed.as_ref());
    let numbers: HashSet<VersionId> =
      passed.flat_map(|it| it.functions.iter().copied()).collect();
    let versions: Vec<_> = numbers
      .into_iter()
      .map(|it| record.versions.get(it))
      .collect();

    Self {
      versions: versions
        .iter()
        .map(|it| (it.name.as_str(), it.digest))
        .collect(),
      names: versions.iter().map(|it| it.name.as_str()).collect(),
      paths: versions
        .iter()
        .map(|it| without_function_arguments(&it.readable))
        .collect(),
    }
  }

  /// What the recorded tests did with a function.
  pub fn coverage(&self, function: &Function) -> Coverage {
    let name = function.name.as_str();

    if self.versions.contains(&(name, function.digest)) {
      return Coverage::Present;
    }

    let path = without_function_arguments(&function.readable);

    if self.names.contains(name) || self.paths.contains(&path) {
      Coverage::Older
    } else {
      Coverage::Never
    }
  }
}
