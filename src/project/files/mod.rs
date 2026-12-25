//! The files that a test can read while it runs.
//!
//! A compiled file needs no entry here: the fingerprints cover it. Another
//! file counts when the source code names it or when a setting asks for it.

mod modules;
mod named;
mod path;
mod readable;
mod walk;

use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;

use anyhow::{Context, Result};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

pub(crate) use modules::add_declared;
pub(crate) use named::Named;
use named::Naming;
pub(crate) use path::relative;
pub(crate) use readable::Readable;
pub(super) use walk::is_generated;
pub(crate) use walk::{mark_generated, source_files};

use super::{Settings, Workspace};
use crate::fingerprint::{Digest, Hasher};
use walk::walk;

/// The digest of each file, by its path in the workspace.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Files(BTreeMap<String, Digest>);

impl Files {
  /// Reads the files of the workspace. It leaves out what git ignores, the
  /// target folders and the files with the records. It also leaves out the
  /// manifests and the lockfile, unless a rule says that tests read them.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read.
  pub fn read<'a>(
    workspace: &Workspace,
    record_files: impl Iterator<Item = &'a PathBuf>,
  ) -> Result<Self> {
    let record_files = record_files.map(std::path::absolute);
    let record_files: HashSet<_> = record_files.collect::<Result<_, _>>()?;
    let mut manifests: HashSet<_> = workspace.manifests().into_iter().collect();
    manifests.insert(workspace.lockfile());
    let mut paths = Vec::new();

    // Find the files.
    for entry in walk(workspace) {
      let entry = entry?;
      let name = relative(&workspace.root, entry.path());
      let is_file = entry.file_type().is_some_and(|kind| kind.is_file());

      let is_left_out = record_files.contains(entry.path())
        || manifests.contains(entry.path())
          && !has_rule(&workspace.settings, &name);

      if is_file && !is_left_out {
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
  ///
  /// Each of these files can be the input of a build script or a macro, so a
  /// change needs a build. [`Readable`] decides whether it affects a test.
  pub fn relevant(
    &self,
    settings: &Settings,
    compiled: &HashSet<String>,
  ) -> Self {
    let is_relevant =
      |path: &str| compiled.contains(path) || !is_ignored(settings, path);

    self.only(is_relevant)
  }

  /// Leaves out the source files that a build does not contain, such as those
  /// of another shard. A file that a rule gives to a test stays.
  pub fn of_build(
    &self,
    settings: &Settings,
    sources: &HashSet<String>,
    is_compiled: impl Fn(&str) -> bool,
  ) -> Self {
    self.only(|path| {
      !sources.contains(path) || is_compiled(path) || has_rule(settings, path)
    })
  }

  /// Whether the file is one of them.
  pub fn contains(&self, path: &str) -> bool {
    self.0.contains_key(path)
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

  /// The paths of all files.
  pub fn paths(&self) -> impl Iterator<Item = &str> {
    self.0.keys().map(String::as_str)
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

/// A file that the settings ask for is never ignored.
fn is_ignored(settings: &Settings, path: &str) -> bool {
  let is_wanted = has_rule(settings, path) || settings.watch.match_path(path);
  !is_wanted && settings.ignore.match_path(path)
}

fn has_rule(settings: &Settings, path: &str) -> bool {
  let mut rules = settings.files.iter();
  rules.any(|rule| rule.paths.match_path(path))
}

#[cfg(test)]
#[path = "tests/files.rs"]
mod tests;
