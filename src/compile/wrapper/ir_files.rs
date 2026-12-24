//! The files of LLVM IR that rustc writes for one crate.

use std::fs::{self, File};
use std::io::BufReader;
use std::path::PathBuf;

use anyhow::{Context, Result};
use rayon::prelude::*;

use super::invocation::Invocation;
use crate::fingerprint::{Definition, ir};

/// The IR files of a crate: one for each codegen unit. rustc writes them into
/// the target folder. A large crate has gigabytes of them, so they are deleted
/// when this value is dropped.
pub(super) struct IrFiles {
  folder: PathBuf,
  /// How the name of each file starts.
  start: String,
}

impl IrFiles {
  /// The files of this crate. Those that a stopped build left are deleted.
  pub fn new(invocation: &Invocation) -> Result<Self> {
    let files = Self {
      folder: invocation.out_dir().to_owned(),
      start: format!("{}.", invocation.file_stem()),
    };

    files.delete()?;
    Ok(files)
  }

  /// Reads the items of all files.
  pub fn definitions(&self) -> Result<Vec<Definition>> {
    let parts: Result<Vec<_>> = self
      .paths()?
      .par_iter()
      .map(|path| {
        let file = File::open(path)?;
        ir::read(BufReader::new(file)).context("cannot read the IR")
      })
      .collect();

    Ok(parts?.into_iter().flatten().collect())
  }

  fn paths(&self) -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();

    if !self.folder.exists() {
      return Ok(paths);
    }

    for entry in fs::read_dir(&self.folder)? {
      let entry = entry?;
      let name = entry.file_name();
      let name = name.to_string_lossy();

      if name.starts_with(&self.start) && name.ends_with(".ll") {
        paths.push(entry.path());
      }
    }

    // The order of a folder differs between machines.
    paths.sort_unstable();
    Ok(paths)
  }

  fn delete(&self) -> Result<()> {
    for path in self.paths()? {
      fs::remove_file(path)?;
    }

    Ok(())
  }
}

impl Drop for IrFiles {
  fn drop(&mut self) {
    // The next build of the crate tries it again.
    let _ = self.delete();
  }
}

#[cfg(test)]
#[path = "tests/ir_files.rs"]
mod tests;
