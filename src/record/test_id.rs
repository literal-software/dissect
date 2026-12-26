//! The name of a test.

use std::fmt;

use serde::{Deserialize, Serialize};

/// The test name that stands for all tests of a program that run without an
/// option.
const WHOLE_PROGRAM: &str = "*";

/// The test name that stands for all tests of a program, with the ignored
/// ones.
const WITH_IGNORED: &str = "* with ignored";

/// A test, or all tests of a program when the runner cannot separate them.
#[derive(
  Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub(crate) struct TestId {
  /// The test program, such as `my-crate::api`.
  pub program: String,
  /// The path of the test inside the program.
  pub name: String,
}

impl TestId {
  /// A single test.
  pub fn new(program: &str, name: &str) -> Self {
    Self {
      program: program.to_owned(),
      name: name.to_owned(),
    }
  }

  /// The package that the program belongs to.
  pub fn package(&self) -> &str {
    let program = self.program.as_str();
    program.split_once("::").map_or(program, |it| it.0)
  }

  /// All tests of a program. A run with the ignored tests has a name of its
  /// own, because a run without them says nothing about them.
  pub fn whole(program: &str, with_ignored: bool) -> Self {
    if with_ignored {
      Self::new(program, WITH_IGNORED)
    } else {
      Self::new(program, WHOLE_PROGRAM)
    }
  }

  /// Whether this is all tests of a program. The name of a single test
  /// cannot start with `*`.
  pub fn is_whole(&self) -> bool {
    self.name.starts_with(WHOLE_PROGRAM)
  }
}

impl fmt::Display for TestId {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(formatter, "{} {}", self.program, self.name)
  }
}
