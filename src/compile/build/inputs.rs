//! Files that a crate can read while it compiles, without a note for Cargo.
//!
//! Cargo follows the source files of a crate, the files that `include_str!`
//! names and the files that a build script declares. A procedural macro can
//! read any other file, for example each file of a folder. Cargo does not see
//! a change of such a file, so the crate would keep its old content. This
//! module finds the crates that must compile again after such a change.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use cargo_metadata::{Package, TargetKind};

use crate::project::{Workspace, relative};

/// The folders of a package whose programs no library contains.
const BESIDE: [&str; 3] = ["tests", "benches", "examples"];

/// A package whose source code is in a folder of this computer.
#[derive(Debug, Default)]
struct Local {
  /// The folder of the manifest.
  folder: PathBuf,
  /// The first source file of each target.
  sources: Vec<PathBuf>,
  /// The first source file of each test, bench and example.
  beside: Vec<PathBuf>,
  /// Whether the package belongs to the workspace.
  is_member: bool,
}

/// The first source file of each crate that a change can concern, although
/// Cargo does not follow the changed files.
///
/// A file counts for the nearest package around it. In a folder with tests,
/// benches or examples, it counts only for these. A file outside every
/// package counts for each crate of the workspace when `watch` names it. Rust
/// source, manifests and ignored files do not count.
pub(super) fn stale_sources(
  workspace: &Workspace,
  changed: &[PathBuf],
) -> HashSet<PathBuf> {
  let packages = Local::all(workspace);
  let settings = &workspace.settings;
  let mut stale = HashSet::new();

  for path in changed.iter().filter(|it| !is_followed(it)) {
    let name = relative(&workspace.root, path);

    if !settings.ignores(&name) {
      let is_watched = settings.watch.match_path(&name);
      let sources = sources_for(&packages, path, is_watched);
      stale.extend(sources.into_iter().cloned());
    }
  }

  stale
}

/// Whether Cargo sees a change of the file without help.
fn is_followed(path: &Path) -> bool {
  let name = path.file_name().and_then(|it| it.to_str());
  let is_manifest = matches!(name, Some("Cargo.toml" | "Cargo.lock"));
  is_manifest || path.extension().is_some_and(|it| it == "rs")
}

fn sources_for<'a>(
  packages: &'a [Local],
  path: &Path,
  is_watched: bool,
) -> Vec<&'a PathBuf> {
  let around = packages.iter().filter(|it| path.starts_with(&it.folder));
  let nearest = around.max_by_key(|it| it.folder.components().count());

  match nearest {
    Some(package) if package.has_beside_library(path) => {
      package.beside.iter().collect()
    }
    Some(package) => package.sources.iter().collect(),
    None if is_watched => {
      let members = packages.iter().filter(|it| it.is_member);
      members.flat_map(|it| &it.sources).collect()
    }
    None => Vec::new(),
  }
}

impl Local {
  /// The packages of the workspace, and those that it uses from other
  /// folders.
  fn all(workspace: &Workspace) -> Vec<Self> {
    let members = workspace.members().into_iter();
    let outside = workspace.dependencies().into_iter();

    members
      .map(|it| Self::of(it, true))
      .chain(
        outside
          .filter(|it| it.source.is_none())
          .map(|it| Self::of(it, false)),
      )
      .collect()
  }

  fn of(package: &Package, is_member: bool) -> Self {
    let is_beside = |kind: &TargetKind| {
      use TargetKind::{Bench, Example, Test};
      matches!(kind, Test | Bench | Example)
    };
    let folder = package.manifest_path.parent();
    let mut local = Self {
      folder: folder.map(Into::into).unwrap_or_default(),
      is_member,
      ..Self::default()
    };

    for target in &package.targets {
      let source = PathBuf::from(&target.src_path);

      if target.kind.iter().any(is_beside) {
        local.beside.push(source.clone());
      }

      local.sources.push(source);
    }

    local
  }

  /// Whether the file is in a folder with tests, benches or examples.
  fn has_beside_library(&self, path: &Path) -> bool {
    let mut folders = BESIDE.iter().map(|it| self.folder.join(it));
    folders.any(|folder| path.starts_with(folder))
  }
}

#[cfg(test)]
#[path = "tests/inputs.rs"]
mod tests;
