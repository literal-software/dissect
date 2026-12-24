//! The crates that the workspace uses and does not contain.
//!
//! Coverage does not count their code. A function of the workspace that
//! refers to one of them depends on that crate and on everything below it.

mod graph;

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use cargo_metadata::{Package, PackageId, TargetKind};

use super::Workspace;
use super::environment::folder_digest;
use crate::fingerprint::{Digest, Hasher};
use graph::Graph;

/// One digest for each crate from outside the workspace.
#[derive(Debug, Default)]
pub(crate) struct Dependencies {
  /// By the name in the code. Each digest also covers the crates below it.
  crates: BTreeMap<String, Digest>,
  /// The packages that link a library in another language. Its functions have
  /// no crate in their names.
  native: Option<Digest>,
}

impl Dependencies {
  /// Reads the dependencies of a workspace.
  ///
  /// # Errors
  ///
  /// Returns an error when the folder of a package cannot be read.
  pub fn read(workspace: &Workspace) -> Result<Self> {
    let packages = workspace.dependencies();
    let own: Result<BTreeMap<&PackageId, Digest>> = packages
      .iter()
      .map(|it| Ok((&it.id, own_digest(workspace, it)?)))
      .collect();
    let graph = Graph::new(workspace.resolve()?, own?);

    let mut crates: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let mut native = Vec::new();

    for package in packages {
      let digest = graph.reach(&package.id);

      if let Some(name) = crate_name(package) {
        crates.entry(name).or_default().push(digest);
      }

      if package.links.is_some() {
        native.push(digest);
      }
    }

    // Two versions of a package share one name.
    let join = |(name, digests)| (name, Digest::of_set(digests));

    Ok(Self {
      crates: crates.into_iter().map(join).collect(),
      native: (!native.is_empty()).then(|| Digest::of_set(native)),
    })
  }

  /// Each crate with its digest.
  pub fn crates(&self) -> impl Iterator<Item = (&str, Digest)> {
    self
      .crates
      .iter()
      .map(|(name, digest)| (name.as_str(), *digest))
  }

  /// The digest of the packages that link a library in another language.
  pub fn native(&self) -> Option<Digest> {
    self.native
  }

  /// One digest for all crates.
  pub fn digest(&self) -> Digest {
    let mut hasher = Hasher::default();

    for (name, digest) in &self.crates {
      hasher.field(name);
      hasher.field(digest);
    }

    hasher.finish()
  }
}

#[cfg(test)]
impl FromIterator<(String, Digest)> for Dependencies {
  fn from_iter<T: IntoIterator<Item = (String, Digest)>>(crates: T) -> Self {
    Self {
      crates: crates.into_iter().collect(),
      native: None,
    }
  }
}

/// The name that the code of other crates uses. A procedural macro has none:
/// its result is a part of the code that calls it.
fn crate_name(package: &Package) -> Option<String> {
  let is_library = |kind: &TargetKind| {
    matches!(kind, TargetKind::Lib | TargetKind::RLib | TargetKind::DyLib)
  };

  let mut targets = package.targets.iter();
  let library = targets.find(|it| it.kind.iter().any(is_library))?;
  Some(library.name.replace('-', "_"))
}

/// The digest of one package without the crates below it.
fn own_digest(workspace: &Workspace, package: &Package) -> Result<Digest> {
  let mut hasher = Hasher::default();
  hasher.field(package.name.as_str());
  hasher.field(package.version.to_string());

  // The source of a registry or of git names one fixed content. A folder can
  // change at any time.
  if let Some(source) = &package.source {
    hasher.field(&source.repr);
  } else {
    let folder = package.manifest_path.parent();
    let folder = folder.context("a package has no folder")?;
    hasher.field(folder_digest(folder.as_std_path())?);
  }

  for request in requests(workspace, package)? {
    hasher.field(request);
  }

  Ok(hasher.finish())
}

/// How the members of the workspace ask for a package: the features decide
/// how it is compiled.
fn requests(workspace: &Workspace, package: &Package) -> Result<Vec<String>> {
  let mut requests = Vec::new();

  for member in workspace.members() {
    for request in &member.dependencies {
      if request.name == package.name.as_str() {
        requests.push(format!("{} {}", member.name, request_text(request)?));
      }
    }
  }

  requests.sort_unstable();
  Ok(requests)
}

fn request_text(request: &cargo_metadata::Dependency) -> Result<String> {
  Ok(serde_json::to_string(&(
    &request.features,
    request.uses_default_features,
    request.optional,
    &request.kind,
    request.target.as_ref().map(ToString::to_string),
  ))?)
}

#[cfg(test)]
#[path = "tests/dependencies.rs"]
mod tests;
