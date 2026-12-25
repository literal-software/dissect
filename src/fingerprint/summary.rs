//! What one compiled crate contains.

use serde::{Deserialize, Serialize};

use super::Digest;

/// The items of one compiled crate and the files it was compiled from.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Summary {
  /// The name of the compiled unit, to find it in the messages of Cargo.
  pub unit: String,
  /// The functions and the statics.
  pub definitions: Vec<Definition>,
  /// The source files, as rustc names them in its dependency file.
  pub sources: Vec<String>,
  /// How long the compiler worked on it, in milliseconds.
  pub millis: u64,
}

/// One compiled function or static.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Definition {
  /// The mangled name.
  pub symbol: String,
  /// The hash of the code, with the content of each constant that it uses.
  pub digest: Digest,
  /// The mangled names of the items that the code refers to.
  pub references: Vec<String>,
  /// How a change of the item reaches a test.
  pub role: Role,
  /// Where the source of the function starts.
  pub source: Option<SourceLine>,
}

/// How a change of an item reaches a test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Role {
  /// Coverage counts each run of the function.
  Counted,
  /// Nothing counts a run: derived code, code of a dependency, a static.
  Silent,
  /// The code can run before `main`, so it belongs to every test.
  Startup,
}

/// A line of a source file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SourceLine {
  /// The path, relative to the workspace.
  pub file: String,
  /// The line number, from 1.
  pub line: u32,
}

impl std::fmt::Display for SourceLine {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(formatter, "{}:{}", self.file, self.line)
  }
}
