//! What one run of a test left behind.

use std::fs;
use std::path::Path;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use super::TestId;
use crate::fingerprint::Digest;
use crate::storage;

/// The result of one test and the functions that it ran.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Trace {
  /// The test.
  pub test: TestId,
  /// Whether it passed.
  pub passed: bool,
  /// How long it took, in milliseconds.
  pub millis: u32,
  /// The functions, by the hash that the profile runtime uses.
  pub functions: Vec<u64>,
}

impl Trace {
  /// Writes the trace into a folder. A second attempt of the same test
  /// replaces the first.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be written.
  pub fn write_into(&self, folder: &Path) -> Result<()> {
    let name = Digest::of(self.test.to_string());
    storage::write(&folder.join(format!("{name}.trace")), self)
  }

  /// Reads every trace of a folder.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read.
  pub fn read_all(folder: &Path) -> Result<Vec<Self>> {
    let mut traces = Vec::new();

    for entry in fs::read_dir(folder)? {
      let path = entry?.path();

      if path.extension().is_some_and(|it| it == "trace") {
        traces.push(storage::read(&path)?);
      }
    }

    Ok(traces)
  }
}
