//! The packages of the workspace and what each of them uses.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::project::{Workspace, relative};

/// The folder of a package, relative to the workspace.
pub(super) type Folder = String;

/// The packages of the workspace, by their names.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(super) struct Packages(BTreeMap<String, Package>);

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Package {
  folder: Folder,
  /// The folders of the packages that it uses, with its own.
  uses: BTreeSet<Folder>,
}

impl Packages {
  /// Reads the packages of a workspace.
  ///
  /// # Errors
  ///
  /// Returns an error when Cargo gave no graph of the packages.
  pub fn read(workspace: &Workspace) -> Result<Self> {
    let nodes = &workspace.resolve()?.nodes;
    let uses: HashMap<_, _> =
      nodes.iter().map(|it| (&it.id, &it.dependencies)).collect();

    let folders: HashMap<_, _> = workspace
      .members()
      .into_iter()
      .filter_map(|it| Some((&it.id, it.manifest_path.parent()?)))
      .map(|(id, it)| (id, relative(&workspace.root, it.as_std_path())))
      .collect();

    let mut packages = BTreeMap::new();

    for member in workspace.members() {
      let mut reached = BTreeSet::from([&member.id]);
      let mut todo = vec![&member.id];

      while let Some(id) = todo.pop() {
        let next = uses.get(id).copied().into_iter().flatten();
        todo.extend(next.filter(|it| reached.insert(it)));
      }

      let folder = folders.get(&member.id);
      let package = Package {
        folder: folder.context("a package has no folder")?.clone(),
        uses: reached
          .into_iter()
          .filter_map(|it| folders.get(it).cloned())
          .collect(),
      };
      packages.insert(member.name.to_string(), package);
    }

    Ok(Self(packages))
  }

  /// The folder of the package that a source file belongs to. `None` means
  /// that it belongs to no package of the workspace.
  pub fn owner(&self, source: &str) -> Option<&Folder> {
    let folders = self.0.values().map(|it| &it.folder);
    let around = folders.filter(|folder| is_in(source, folder));
    around.max_by_key(|folder| folder.len())
  }

  /// Whether the file is in this package, and in no other one inside it.
  pub fn owns(&self, package: &str, path: &str) -> bool {
    let package = self.0.get(package);
    package.is_some_and(|it| self.owner(path) == Some(&it.folder))
  }

  /// Whether the package uses the one in the folder.
  pub fn uses(&self, package: &str, folder: &Folder) -> bool {
    let package = self.0.get(package);
    package.is_some_and(|it| it.uses.contains(folder))
  }
}

fn is_in(path: &str, folder: &str) -> bool {
  let rest = path.strip_prefix(folder);
  folder.is_empty() || rest.is_some_and(|it| it.starts_with('/'))
}

#[cfg(test)]
impl Packages {
  /// Packages for a test: the name, the folder and the used folders.
  pub fn of(packages: &[(&str, &str, &[&str])]) -> Self {
    let packages = packages.iter().map(|(name, folder, uses)| {
      let package = Package {
        folder: (*folder).to_owned(),
        uses: uses.iter().map(ToString::to_string).collect(),
      };
      ((*name).to_owned(), package)
    });
    Self(packages.collect())
  }
}

#[cfg(test)]
#[path = "tests/packages.rs"]
mod tests;
