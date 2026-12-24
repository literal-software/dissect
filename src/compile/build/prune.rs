//! Deletes the dependencies that a build no longer uses.
//!
//! Cargo never deletes a crate from the target folder. A folder that goes
//! from one CI run to the next would grow with every update of a dependency.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::project::Workspace;

/// The folders in which Cargo keeps the crates.
const CRATE_FOLDERS: [&str; 3] = ["build", "deps", ".fingerprint"];

/// The number of digits in the identity that Cargo gives a crate.
const IDENTITY_LENGTH: usize = 16;

/// The identities in a path that Cargo names.
pub(super) fn identities(path: &str) -> impl Iterator<Item = String> + '_ {
  path
    .split(|it: char| !it.is_alphanumeric())
    .filter(|part| is_identity(part))
    .map(str::to_owned)
}

/// Deletes each dependency whose identity is not in the set.
///
/// The crates of the workspace stay. The path of a program has no identity,
/// so Cargo's messages do not show whether it is in use.
///
/// # Errors
///
/// Returns an error when a folder cannot be read or deleted.
pub(crate) fn prune(
  workspace: &Workspace,
  used: &HashSet<String>,
) -> Result<()> {
  let members = member_names(workspace);
  let is_unused = |name: &str, identity: &str| {
    let name = name.replace('-', "_");
    let library = name.strip_prefix("lib").unwrap_or(&name);
    let is_member = members.contains(&name) || members.contains(library);
    !is_member && !used.contains(identity)
  };

  for profile in entries(&workspace.build_folder())? {
    for folder in CRATE_FOLDERS {
      for path in unused(&profile.join(folder), &is_unused)? {
        delete(&path)?;
      }
    }
  }

  Ok(())
}

/// The names of the packages and of their targets, as rustc writes them.
fn member_names(workspace: &Workspace) -> HashSet<String> {
  let mut names = HashSet::new();

  for package in workspace.members() {
    names.insert(package.name.replace('-', "_"));
    let targets = package.targets.iter();
    names.extend(targets.map(|it| it.name.replace('-', "_")));
  }

  names
}

/// The entries of a folder that belong to an unused crate.
fn unused(
  folder: &Path,
  is_unused: &impl Fn(&str, &str) -> bool,
) -> Result<Vec<PathBuf>> {
  let mut found = Vec::new();

  for path in entries(folder)? {
    let name = file_name(&path);
    let stem = name.split('.').next().unwrap_or_default();

    match stem.rsplit_once('-') {
      // `name-identity`, with any extension.
      Some((name, identity)) if is_identity(identity) => {
        if is_unused(name, identity) {
          found.push(path);
        }
      }
      // A newer Cargo has one folder for each package, with one folder in it
      // for each identity.
      _ => {
        let builds = entries(&path)?.into_iter();
        found.extend(builds.filter(|it| {
          let identity = file_name(it);
          is_identity(&identity) && is_unused(&name, &identity)
        }));
      }
    }
  }

  Ok(found)
}

/// The paths in a folder. A missing folder and a file have none.
fn entries(folder: &Path) -> Result<Vec<PathBuf>> {
  if !folder.is_dir() {
    return Ok(Vec::new());
  }

  let entries = fs::read_dir(folder)
    .with_context(|| format!("cannot read {}", folder.display()))?;
  entries.map(|entry| Ok(entry?.path())).collect()
}

fn delete(path: &Path) -> Result<()> {
  if path.is_dir() {
    fs::remove_dir_all(path)
  } else {
    fs::remove_file(path)
  }
  .with_context(|| format!("cannot delete {}", path.display()))
}

fn file_name(path: &Path) -> String {
  let name = path.file_name().unwrap_or_default();
  name.to_string_lossy().into_owned()
}

fn is_identity(text: &str) -> bool {
  text.len() == IDENTITY_LENGTH && text.bytes().all(|it| it.is_ascii_hexdigit())
}

#[cfg(test)]
#[path = "tests/prune.rs"]
mod tests;
