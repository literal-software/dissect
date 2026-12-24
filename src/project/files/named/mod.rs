//! The files that the source code names.
//!
//! A test opens a file by a path, and most paths are a string in the source.
//! A string can name the file, the end of its path, or a folder around it.

mod literals;
mod packages;
mod paths;

use std::collections::{BTreeMap, HashSet};

use anyhow::Result;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::project::Workspace;
use packages::{Folder, Packages};
use paths::Paths;

/// The paths that each package names.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct Named {
  /// By the folder of the package. `None` holds the source files that belong
  /// to no package of the workspace.
  paths: BTreeMap<Option<Folder>, Paths>,
  packages: Packages,
}

impl Named {
  /// Reads the string literals of the source files. A file that is no Rust
  /// source or that cannot be read has none.
  ///
  /// # Errors
  ///
  /// Returns an error when Cargo gave no graph of the packages.
  pub fn read(
    workspace: &Workspace,
    sources: &HashSet<String>,
  ) -> Result<Self> {
    let packages = Packages::read(workspace)?;
    let found: Vec<_> = sources
      .par_iter()
      .filter(|source| source.ends_with(".rs") && !source.starts_with(".."))
      .filter_map(|source| {
        let text = std::fs::read_to_string(workspace.root.join(source)).ok()?;
        let owner = packages.owner(source);
        let folder = owner.map_or("", String::as_str);
        Some((owner.cloned(), Paths::in_source(source, folder, &text)))
      })
      .collect();

    Ok(Self::new(packages, found))
  }

  /// Whether a test library writes and reads the file for the tests of this
  /// package. The library calculates the path, so no source file names it.
  pub fn is_kept_for(&self, package: &str, path: &str) -> bool {
    is_kept_by_library(path) && self.packages.owns(package, path)
  }

  /// The packages that name the file or a folder around it.
  pub fn by(&self, path: &str) -> Vec<Naming<'_>> {
    let naming = self.paths.iter().filter(|(_, paths)| paths.contains(path));
    naming
      .map(|(folder, _)| Naming {
        folder: folder.as_ref(),
        packages: &self.packages,
      })
      .collect()
  }

  fn new(packages: Packages, found: Vec<(Option<Folder>, Paths)>) -> Self {
    let mut paths: BTreeMap<_, Paths> = BTreeMap::new();

    for (owner, more) in found {
      paths.entry(owner).or_default().append(more);
    }

    Self { paths, packages }
  }
}

/// The snapshots of insta and the failed cases of proptest.
fn is_kept_by_library(path: &str) -> bool {
  let in_folder = path.split('/').any(|it| it == "proptest-regressions");
  in_folder
    || path.ends_with(".proptest-regressions")
    || path.ends_with(".snap")
}

/// A package that names a file.
pub(crate) struct Naming<'a> {
  folder: Option<&'a Folder>,
  packages: &'a Packages,
}

impl Naming<'_> {
  /// Whether the tests of a package can run the code of this one. `ran` tells
  /// whether the test ran a source file: a test can start other programs.
  pub fn is_reached_by(&self, package: &str, ran: &[&str]) -> bool {
    let Some(folder) = self.folder else {
      return true;
    };

    self.packages.uses(package, folder)
      || ran.iter().any(|it| self.packages.owner(it) == Some(folder))
  }
}

#[cfg(test)]
#[path = "tests/named.rs"]
mod tests;
