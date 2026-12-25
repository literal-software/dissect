//! The files that go from the planning machine to the others.

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use super::Chunk;
use crate::fingerprint::{Digest, Index};
use crate::project::{BuildOptions, Environment, Files, Named, Settings};
use crate::record::{Snapshot, TestId};

/// Everything that a run and a merge need to know about the build.
#[derive(Serialize, Deserialize)]
pub(crate) struct Bundle {
  /// The digest of everything that the result of the tests depends on.
  pub state: Digest,
  /// The options of the build.
  pub options: BuildOptions,
  /// The compiler and the build settings.
  pub environment: Environment,
  /// The compiled functions.
  pub index: Index,
  /// How long the compiler worked on the test programs, in milliseconds.
  pub compile_millis: u64,
  /// The files of the project.
  pub files: Files,
  /// The packages from outside the workspace.
  pub dependencies: Digest,
  /// The files that the compiler read for this build.
  pub compiled: HashSet<String>,
  /// The source files of the workspace crates.
  pub sources: HashSet<String>,
  /// The paths that the source files name.
  pub named: Named,
  /// The settings of the project.
  pub settings: Settings,
  /// Every test of the project.
  pub all_tests: BTreeSet<TestId>,
  /// The tests that a full run would run.
  pub active_tests: BTreeSet<TestId>,
  /// Whether tests with `#[ignore]` run too.
  pub include_ignored: bool,
  /// The selected tests.
  pub chunks: Vec<Chunk>,
}

impl Bundle {
  /// The file with the compiled tests.
  pub fn archive(folder: &Path) -> PathBuf {
    folder.join("tests.tar.zst")
  }

  /// The file with the record that the plan compared with the build.
  pub fn record(folder: &Path) -> PathBuf {
    folder.join("record")
  }

  /// The chunk with this number, from 1.
  ///
  /// # Errors
  ///
  /// Returns an error when the plan has no such chunk.
  pub fn chunk(&self, number: usize) -> Result<&Chunk> {
    let position = number.checked_sub(1);
    let chunk = position.and_then(|position| self.chunks.get(position));
    chunk.with_context(|| {
      format!(
        "the plan has {} chunks and no chunk {number}",
        self.chunks.len()
      )
    })
  }

  /// The state of the project that the plan belongs to.
  pub fn snapshot(&self) -> Snapshot<'_> {
    Snapshot {
      environment: &self.environment,
      index: &self.index,
      compile_millis: self.compile_millis,
      files: &self.files,
      dependencies: self.dependencies,
      compiled: &self.compiled,
      sources: &self.sources,
      named: &self.named,
      settings: &self.settings,
    }
  }
}
