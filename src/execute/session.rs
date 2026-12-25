//! The folder that a run shares with its workers.

use std::collections::HashMap;
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tempfile::TempDir;

use crate::project::host;
use crate::record::Trace;
use crate::storage;

/// The variable that names the folder of the session.
pub(super) const SESSION_FOLDER: &str = "CARGO_DISSECT_SESSION";

/// The argument that tells this program to act as the worker.
pub(super) const WORKER: &str = "__test";

/// The name of the file that tells the workers what to do.
const TASK: &str = "task";

/// What the workers do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Task {
  /// Only list tests. Nothing is recorded.
  List,
  /// Record each test. The runner starts one process for each.
  EachTest,
  /// Record whole test programs, by the path of the executable.
  WholePrograms(HashMap<PathBuf, ProgramTask>),
}

/// What a worker does with one test program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct ProgramTask {
  /// The name of the program.
  pub id: String,
  /// Whether it runs.
  pub selected: bool,
  /// Whether its ignored tests run too.
  pub with_ignored: bool,
}

/// A run of the tests.
pub(super) struct Session {
  folder: TempDir,
}

impl Session {
  /// Starts a session.
  ///
  /// # Errors
  ///
  /// Returns an error when the temporary folder cannot be written.
  pub fn start(task: &Task) -> Result<Self> {
    let folder = tempfile::Builder::new().prefix("dissect-").tempdir()?;
    storage::write(&folder.path().join(TASK), task)?;
    Ok(Self { folder })
  }

  /// Makes Cargo and nextest start each test program through the worker.
  ///
  /// # Errors
  ///
  /// Returns an error when the host platform is unknown.
  pub fn attach(&self, command: &mut Command) -> Result<()> {
    let program = env::current_exe().context("cannot find this program")?;
    let runner = format!("{} {WORKER}", program.display());

    command
      .env(runner_variable()?, runner)
      .env(SESSION_FOLDER, self.folder.path());
    Ok(())
  }

  /// The traces of the tests that ended.
  ///
  /// # Errors
  ///
  /// Returns an error when a trace cannot be read.
  pub fn traces(&self) -> Result<Vec<Trace>> {
    Trace::read_all(self.folder.path())
  }
}

/// Reads the task in the worker.
pub(super) fn task(folder: &Path) -> Result<Task> {
  storage::read(&folder.join(TASK))
}

/// The variable in which Cargo looks for the runner of the host platform.
fn runner_variable() -> Result<String> {
  let host = host()?.to_uppercase().replace(['-', '.'], "_");
  Ok(format!("CARGO_TARGET_{host}_RUNNER"))
}
