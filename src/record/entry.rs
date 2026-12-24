//! The entry of one test.

use std::rc::Rc;

use super::VersionId;
use crate::fingerprint::Digest;
use crate::project::Files;

/// The last result of a test.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Entry {
  /// How long the test took, in milliseconds.
  pub millis: u32,
  /// What the test used, if it passed. A test that failed runs again until
  /// it passes.
  pub passed: Option<Passed>,
}

/// What a test used in the run that passed.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Passed {
  /// The functions that ran, in ascending order.
  pub functions: Vec<VersionId>,
  /// The files that the test can read.
  pub files: Rc<Files>,
  /// The digest of the code that runs before `main`.
  pub startup: Digest,
}

impl Entry {
  /// The entry of a test that failed.
  pub fn failed(millis: u32) -> Self {
    Self {
      millis,
      passed: None,
    }
  }
}
