//! The files that a test can read while it runs.
//!
//! A compiled file needs no entry here: the fingerprints cover it. Any other
//! file can be the input of a test, so it counts for every test until a
//! setting says otherwise.

use std::collections::{BTreeMap, HashSet};
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result};
use ignore::{DirEntry, WalkBuilder};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Settings, Workspace};
use crate::fingerprint::{Digest, Hasher};

/// The file that marks a folder of generated files, as Cargo does for its
/// target folder. See <https://bford.info/cachedir/>.
pub const CACHE_TAG: &str = "CACHEDIR.TAG";

const CACHE_SIGNATURE: &str = "Signature: 8a477f597d28d172789f06886806bc55\n";

/// The digest of each file, by its path in the workspace.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Files(BTreeMap<String, Digest>);

impl Files {
  /// Reads the files of the workspace. It leaves out what git ignores, the
  /// manifests, the target folders and the file with the records.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read.
  pub fn read(workspace: &Workspace, record_file: &Path) -> Result<Self> {
    let mut left_out: HashSet<_> = workspace.manifests().into_iter().collect();
    left_out.insert(std::path::absolute(record_file)?);
    let mut paths = Vec::new();

    // Find the files.
    for entry in walk(workspace) {
      let entry = entry?;
      let name = relative(&workspace.root, entry.path());
      let is_file = entry.file_type().is_some_and(|kind| kind.is_file());

      if is_file && !left_out.contains(entry.path()) {
        paths.push((name, entry.into_path()));
      }
    }

    // Hash them in parallel.
    let digests: Result<_> = paths
      .into_par_iter()
      .map(|(name, path)| {
        let bytes = std::fs::read(&path)
          .with_context(|| format!("cannot read {}", path.display()))?;
        Ok((name, Digest::of(bytes)))
      })
      .collect();

    Ok(Self(digests?))
  }

  /// Leaves out the files that the settings ignore. A file that is compiled
  /// into the code, such as a README in a doc comment, stays.
  pub fn relevant(
    &self,
    settings: &Settings,
    compiled: &HashSet<String>,
  ) -> Self {
    let is_relevant =
      |path: &str| compiled.contains(path) || !is_ignored(settings, path);

    self.only(is_relevant)
  }

  /// The files whose path passes the test.
  pub fn only(&self, keep: impl Fn(&str) -> bool) -> Self {
    let kept = self.0.iter().filter(|(path, _)| keep(path));
    Self(kept.map(|(path, digest)| (path.clone(), *digest)).collect())
  }

  /// One digest for all files.
  pub fn digest(&self) -> Digest {
    let mut hasher = Hasher::default();

    for (path, digest) in &self.0 {
      hasher.field(path);
      hasher.field(digest);
    }

    hasher.finish()
  }

  /// The paths that were added, edited or deleted.
  pub fn changes(&self, other: &Self) -> Vec<String> {
    let paths = self.0.keys().chain(other.0.keys());
    let mut changed: Vec<_> = paths
      .filter(|path| self.0.get(*path) != other.0.get(*path))
      .cloned()
      .collect();

    changed.sort_unstable();
    changed.dedup();
    changed
  }
}

impl FromIterator<(String, Digest)> for Files {
  fn from_iter<T: IntoIterator<Item = (String, Digest)>>(files: T) -> Self {
    Self(files.into_iter().collect())
  }
}

/// The path from a folder, with `/` between its parts on every platform. A
/// path such as `src/../data` becomes `data`.
pub fn relative(folder: &Path, path: &Path) -> String {
  let mut inside = PathBuf::new();

  for part in path.strip_prefix(folder).unwrap_or(path).components() {
    match part {
      Component::CurDir => {}
      Component::ParentDir if inside.file_name().is_some() => {
        inside.pop();
      }
      part => inside.push(part),
    }
  }

  inside.to_string_lossy().replace('\\', "/")
}

/// A file with a rule is never ignored.
fn is_ignored(settings: &Settings, path: &str) -> bool {
  let has_rule = settings
    .files
    .iter()
    .any(|rule| rule.paths.match_path(path));
  !has_rule && settings.ignore.match_path(path)
}

fn walk(workspace: &Workspace) -> ignore::Walk {
  let target = workspace.target_folder().to_owned();

  WalkBuilder::new(&workspace.root)
    .hidden(false)
    .require_git(false)
    .filter_entry(move |entry| entry.path() != target && !is_generated(entry))
    .build()
}

/// Whether the entry is the git folder or a folder of generated files.
fn is_generated(entry: &DirEntry) -> bool {
  entry.file_name() == ".git" || entry.path().join(CACHE_TAG).exists()
}

/// Marks a folder whose files do not belong to the project.
///
/// # Errors
///
/// Returns an error when the folder cannot be written.
pub fn mark_generated(folder: &Path) -> Result<()> {
  std::fs::create_dir_all(folder)?;
  std::fs::write(folder.join(CACHE_TAG), CACHE_SIGNATURE)?;
  Ok(())
}

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;
