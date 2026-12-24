//! The files that go from the planning machine to the others.

use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use super::{Chunk, Document};
use crate::fingerprint::Index;
use crate::project::{BuildOptions, Environment, Files, Settings};
use crate::record::{Snapshot, TestId};
use crate::storage;

/// Everything that a run and a merge need to know about the build.
#[derive(Serialize, Deserialize)]
pub(crate) struct Bundle {
  /// The options of the build.
  pub options: BuildOptions,
  /// The compiler and the build settings.
  pub environment: Environment,
  /// The compiled functions.
  pub index: Index,
  /// The files of the project.
  pub files: Files,
  /// The source files of the workspace crates.
  pub sources: HashSet<String>,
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
  /// Writes the bundle and its readable plan into a folder.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be written.
  pub fn write(&self, folder: &Path) -> Result<()> {
    storage::write(&folder.join("state"), self)?;
    let plan = serde_json::to_string_pretty(&Document::of(self))?;
    fs::write(folder.join("plan.json"), plan + "\n")?;
    Ok(())
  }

  /// Reads a bundle.
  ///
  /// # Errors
  ///
  /// Returns an error when the folder holds no plan.
  pub fn read(folder: &Path) -> Result<Self> {
    storage::read(&folder.join("state"))
      .with_context(|| format!("{} holds no plan", folder.display()))
  }

  /// The file with the compiled tests.
  pub fn archive(folder: &Path) -> PathBuf {
    folder.join("tests.tar.zst")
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
      files: &self.files,
      sources: &self.sources,
      settings: &self.settings,
    }
  }
}
