//! The file that carries a plan to the other machines.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use super::{Bundle, Document};
use crate::storage;

/// The result of `plan`.
#[derive(Serialize, Deserialize)]
pub(crate) enum Plan {
  /// Every test passed on this state of the project before. The value is the
  /// number of tests.
  UpToDate(usize),
  /// The compiled tests and their parts.
  Tests(Box<Bundle>),
}

impl Plan {
  /// Writes the plan and its readable form into a folder.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be written.
  pub fn write(&self, folder: &Path) -> Result<()> {
    let document = match self {
      Self::UpToDate(tests) => Document::empty(*tests),
      Self::Tests(bundle) => Document::of(bundle),
    };

    storage::write(&folder.join("state"), self)?;
    let document = serde_json::to_string_pretty(&document)?;
    fs::write(folder.join("plan.json"), document + "\n")?;
    Ok(())
  }

  /// Reads a plan.
  ///
  /// # Errors
  ///
  /// Returns an error when the folder holds no plan.
  pub fn read(folder: &Path) -> Result<Self> {
    storage::read(&folder.join("state"))
      .with_context(|| format!("{} holds no plan", folder.display()))
  }

  /// The tests of the plan.
  ///
  /// # Errors
  ///
  /// Returns an error when every test is up to date.
  pub fn into_tests(self) -> Result<Bundle> {
    match self {
      Self::UpToDate(_) => bail!("the plan has no tests to run"),
      Self::Tests(bundle) => Ok(*bundle),
    }
  }
}
