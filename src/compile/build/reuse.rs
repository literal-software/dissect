//! Lets Cargo reuse the crates of an earlier build after a new checkout.
//!
//! Cargo compiles a crate again when a source file is newer than the crate.
//! A new checkout gives every file a new time, so nothing in the restored
//! target folder would count. This module keeps the content that the last
//! build saw and gives an unchanged file an old time.
//!
//! Cargo does not follow each file that a crate reads while it compiles. So
//! the first source file of a crate also gets the present time when another
//! file of its package changed: see [`stale_sources`].

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use anyhow::{Context, Result};
use rayon::prelude::*;

use super::inputs::stale_sources;
use crate::fingerprint::Digest;
use crate::project::{Workspace, source_files};
use crate::storage;
use crate::timings::{Phase, time};

/// 2000-01-01. It is older than any build.
const OLD: Duration = Duration::from_secs(946_684_800);

/// The content of each file at the time of the last build.
type Contents = BTreeMap<PathBuf, Digest>;

/// Gives each file a time that agrees with its content: an old one when the
/// last build saw the same content, and the present one otherwise. A source
/// file that a change of another file concerns also gets the present time.
///
/// # Errors
///
/// Returns an error when a file cannot be read or changed.
pub(crate) fn restore_times(workspace: &Workspace) -> Result<()> {
  restore(workspace, &workspace.contents_file())
}

/// Does the same for libraries that another machine compiled. Without them,
/// the files keep their times.
///
/// # Errors
///
/// Returns an error when a file cannot be read or changed.
pub(crate) fn restore_library_times(workspace: &Workspace) -> Result<()> {
  let file = workspace.library_contents_file();

  if file.exists() {
    restore(workspace, &file)?;
  }

  Ok(())
}

fn restore(workspace: &Workspace, file: &Path) -> Result<()> {
  let built: Contents = storage::read(file).unwrap_or_default();
  let now = SystemTime::now();
  let present = read(workspace)?;
  let stale = stale_sources(workspace, &changes(&built, &present));

  present.into_par_iter().try_for_each(|(path, digest)| {
    let is_built = built.get(&path) == Some(&digest) && !stale.contains(&path);
    let time = if is_built {
      SystemTime::UNIX_EPOCH + OLD
    } else {
      now
    };

    set_time(&path, time)
  })
}

/// The files that were added, edited or deleted since a build.
fn changes(built: &Contents, present: &Contents) -> Vec<PathBuf> {
  let edited = present
    .iter()
    .filter(|(path, digest)| built.get(*path) != Some(*digest));
  let deleted = built.keys().filter(|path| !present.contains_key(*path));

  edited
    .map(|(path, _)| path)
    .chain(deleted)
    .cloned()
    .collect()
}

/// Runs a build and keeps the content that it saw in the file. After a failed
/// build, some crates are new and others are not, so nothing is kept.
///
/// # Errors
///
/// Returns the error of the build, or an error when a file cannot be read.
pub(super) fn remember<T>(
  workspace: &Workspace,
  file: &Path,
  build: impl FnOnce() -> Result<T>,
) -> Result<T> {
  let contents = read(workspace)?;

  // The build can also change the libraries.
  for old in [file, &workspace.library_contents_file()] {
    if old.exists() {
      fs::remove_file(old)?;
    }
  }

  let output = time(Phase::Build, build)?;
  storage::write(file, &contents)?;
  Ok(output)
}

fn read(workspace: &Workspace) -> Result<Contents> {
  time(Phase::SourceFiles, || digests(workspace))
}

fn digests(workspace: &Workspace) -> Result<Contents> {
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
