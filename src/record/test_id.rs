//! The name of a test.

use std::fmt;

use serde::{Deserialize, Serialize};

/// The test name that stands for all tests of a program.
const WHOLE_PROGRAM: &str = "*";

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

  /// All tests of a program.
  pub fn whole(program: &str) -> Self {
    Self::new(program, WHOLE_PROGRAM)
  }
}

impl fmt::Display for TestId {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(formatter, "{} {}", self.program, self.name)
  }
}
