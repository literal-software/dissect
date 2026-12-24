//! The readable form of a plan, for scripts and CI systems.

use serde::Serialize;

use super::Bundle;

/// The content of `plan.json`.
#[derive(Debug, Serialize)]
pub(super) struct Document {
  /// The number of tests that a full run would run.
  pub total: usize,
  /// The number of tests that run.
  pub selected: usize,
  /// One entry for each machine.
  pub chunks: Vec<ChunkDocument>,
}

/// One chunk of a plan.
#[derive(Debug, Serialize)]
pub(super) struct ChunkDocument {
  /// The number for `cargo dissect run --chunk`.
  pub number: usize,
  /// The expected time of all tests together, in milliseconds.
  pub millis: u64,
  /// The names of the tests.
  pub tests: Vec<String>,
}

impl Document {
  /// Describes a plan without tests to run.
  pub fn empty(total: usize) -> Self {
    Self {
      total,
      selected: 0,
      chunks: Vec::new(),
    }
  }

  /// Describes a bundle.
  pub fn of(bundle: &Bundle) -> Self {
    let chunks = bundle.chunks.iter().enumerate();

    Self {
      total: bundle.active_tests.len(),
      selected: bundle.chunks.iter().map(|it| it.tests.len()).sum(),
      chunks: chunks
        .map(|(position, chunk)| ChunkDocument {
          number: position + 1,
          millis: chunk.millis,
          tests: chunk.tests.iter().map(ToString::to_string).collect(),
        })
        .collect(),
    }
  }
}
