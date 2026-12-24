//! The packages of the workspace, what each of them uses, and which code
//! belongs to one test program only.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use anyhow::{Context, Result};
use cargo_metadata::Package as Member;
use serde::{Deserialize, Serialize};

use crate::project::{Workspace, relative};
use crate::record::TestId;

/// The folder of a package, relative to the workspace.
pub(super) type Folder = String;

/// The code that a source file belongs to.
#[derive(
  Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub(super) enum Owner {
  /// Any program can use the code of the package in this folder.
  Package(Folder),
  /// Only the test program with this name has the code.
  Program(String),
}

/// The packages of the workspace.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(super) struct Packages {
  by_name: BTreeMap<String, Package>,
  /// The folder or the only file of each program in `tests/`, by the name of
  /// the program.
  programs: BTreeMap<String, String>,
}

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

    let mut packages = Self::default();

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
      packages.by_name.insert(member.name.to_string(), package);
      packages.programs.extend(programs(workspace, member));
    }

    Ok(packages)
  }

  /// What a source file belongs to. `None` means that it belongs to no
  /// package of the workspace.
  pub fn owner(&self, source: &str) -> Option<Owner> {
    let mut programs = self.programs.iter();
    let program = programs.find(|(_, place)| is_in(source, place));

    program.map_or_else(
      || self.folder(source).cloned().map(Owner::Package),
      |(name, _)| Some(Owner::Program(name.clone())),
    )
  }

  /// The folder of the package that a file is in.
  pub fn folder(&self, source: &str) -> Option<&Folder> {
    let folders = self.by_name.values().map(|it| &it.folder);
    let around = folders.filter(|folder| is_in(source, folder));
    around.max_by_key(|folder| folder.len())
  }

  /// Whether the file is in this package, and in no other one inside it.
  pub fn owns(&self, package: &str, path: &str) -> bool {
    let package = self.by_name.get(package);
    package.is_some_and(|it| self.folder(path) == Some(&it.folder))
  }

  /// Whether a test program contains the code of the owner.
  pub fn contains(&self, test: &TestId, owner: &Owner) -> bool {
    match owner {
      Owner::Program(name) => *name == test.program,
      Owner::Package(folder) => {
        let package = self.by_name.get(test.package());
        package.is_some_and(|it| it.uses.contains(folder))
      }
    }
  }
}

/// The programs in `tests/` with the place of their code.
fn programs(workspace: &Workspace, package: &Member) -> Vec<(String, String)> {
  let targets = package.targets.iter().filter(|it| it.is_test());

  targets
    .map(|target| {
      let source = relative(&workspace.root, target.src_path.as_std_path());
      let folder = source.strip_suffix("/main.rs").map(str::to_owned);
      let name = format!("{}::{}", package.name, target.name);
      (name, folder.unwrap_or(source))
    })
    .collect()
}

/// Whether the path is the place or a file in it.
fn is_in(path: &str, place: &str) -> bool {
  let rest = path.strip_prefix(place);
  let is_there = |it: &str| it.is_empty() || it.starts_with('/');
  place.is_empty() || rest.is_some_and(is_there)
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

    Self {
      by_name: packages.collect(),
      programs: BTreeMap::new(),
    }
  }

  /// Adds a program in `tests/`.
  pub fn with_program(mut self, name: &str, place: &str) -> Self {
    self.programs.insert(name.to_owned(), place.to_owned());
    self
  }
}

#[cfg(test)]
#[path = "tests/packages.rs"]
mod tests;
