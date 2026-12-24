//! What was decided for one test, and why.

use crate::record::{TestId, VersionId};

use super::Cause;

/// Whether a test runs.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Decision {
  /// The test.
  pub test: TestId,
  /// Why it runs. A test without a reason does not run.
  pub reasons: Vec<Reason>,
}

impl Decision {
  /// Whether the test runs.
  pub fn is_selected(&self) -> bool {
    !self.reasons.is_empty()
  }
}

/// Why a test runs.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Reason {
  /// The command asks for every test.
  Forced,
  /// No earlier result counts, because these parts of the environment
  /// changed.
  Environment(Vec<String>),
  /// The test has no result yet.
  New,
  /// The last run of the test failed.
  Failed,
  /// Code that runs before `main` changed.
  Startup,
  /// A function that the test ran changed.
  Function(VersionId, Cause),
  /// A file that the test can read changed.
  File(String),
}
