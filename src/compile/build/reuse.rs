//! Lets Cargo reuse the crates of an earlier build after a new checkout.
//!
//! Cargo compiles a crate again when a source file is newer than the crate.
//! A new checkout gives every file a new time, so nothing in the restored
//! target folder would count. This module keeps the content that the last
//! build saw and gives an unchanged file an old time.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result};
use rayon::prelude::*;

use crate::fingerprint::Digest;
use crate::project::{Workspace, source_files};
use crate::storage;

/// 2000-01-01. It is older than any build.
const OLD: Duration = Duration::from_secs(946_684_800);

/// The content of each file at the time of the last build.
type Contents = BTreeMap<PathBuf, Digest>;

/// Gives each file a time that agrees with its content: an old one when the
/// last build saw the same content, and the present one otherwise.
///
/// # Errors
///
/// Returns an error when a file cannot be read or changed.
pub(crate) fn restore_times(workspace: &Workspace) -> Result<()> {
  let built: Contents =
    storage::read(&workspace.contents_file()).unwrap_or_default();
  let now = SystemTime::now();

  read(workspace)?
    .into_par_iter()
    .try_for_each(|(path, digest)| {
      let is_built = built.get(&path) == Some(&digest);
      let time = if is_built {
        SystemTime::UNIX_EPOCH + OLD
      } else {
        now
      };

      set_time(&path, time)
    })
}

/// Runs a build and keeps the content that it saw. After a failed build,
/// some crates are new and others are not, so nothing is kept.
///
/// # Errors
///
/// Returns the error of the build, or an error when a file cannot be read.
pub(super) fn remember<T>(
  workspace: &Workspace,
  build: impl FnOnce() -> Result<T>,
) -> Result<T> {
  let file = workspace.contents_file();
  let contents = read(workspace)?;

  if file.exists() {
    fs::remove_file(&file)?;
  }

  let output = build()?;
  storage::write(&file, &contents)?;
  Ok(output)
}

fn read(workspace: &Workspace) -> Result<Contents> {
  source_files(workspace)?
    .into_par_iter()
    .map(|path| {
      let bytes = fs::read(&path)
        .with_context(|| format!("cannot read {}", path.display()))?;
      Ok((path, Digest::of(bytes)))
    })
    .collect()
}

fn set_time(path: &Path, time: SystemTime) -> Result<()> {
  File::options()
    .write(true)
    .open(path)
    .and_then(|file| file.set_modified(time))
    .with_context(|| format!("cannot change the time of {}", path.display()))
}
