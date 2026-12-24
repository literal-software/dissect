//! One number for each version of a function.
//!
//! Thousands of tests run the same functions. The record keeps each name and
//! each digest once, and the entries refer to them by number.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::fingerprint::{Digest, Function};

/// The number of a [`Version`].
pub(crate) type VersionId = u32;

/// A function as it was when a test ran it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) struct Version {
  /// The mangled name without its disambiguators.
  pub name: String,
  /// The path as a person writes it.
  pub readable: String,
  /// The hash of the function's own code.
  pub own: Digest,
  /// The hash that also covers the uncounted code that it reaches.
  pub digest: Digest,
}

impl Version {
  /// The version that a build has.
  pub fn of(function: &Function) -> Self {
    Self {
      name: function.name.clone(),
      readable: function.readable.clone(),
      own: function.own,
      digest: function.digest,
    }
  }
}

/// The versions by number.
#[derive(Debug, Default)]
pub(crate) struct Interner {
  versions: Vec<Version>,
  numbers: HashMap<Version, VersionId>,
}

impl Interner {
  /// The number of a version. A new version gets the next number.
  pub fn insert(&mut self, version: Version) -> VersionId {
    if let Some(number) = self.numbers.get(&version) {
      return *number;
    }

    let number = VersionId::try_from(self.versions.len())
      .expect("a record has fewer than four billion versions");
    self.numbers.insert(version.clone(), number);
    self.versions.push(version);
    number
  }

  /// The version with this number.
  pub fn get(&self, number: VersionId) -> &Version {
    &self.versions[number as usize]
  }

  /// All versions, in the order of their numbers.
  pub fn all(&self) -> &[Version] {
    &self.versions
  }
}

impl From<Vec<Version>> for Interner {
  fn from(versions: Vec<Version>) -> Self {
    let mut interner = Self::default();

    for version in versions {
      interner.insert(version);
    }

    interner
  }
}
