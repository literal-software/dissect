//! The test programs of a build.

use std::path::PathBuf;

use cargo_metadata::{Artifact, TargetKind};

/// A compiled test program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Program {
  /// The name that nextest gives the program, such as `my-crate::api`.
  pub id: String,
  /// The executable.
  pub path: PathBuf,
}

impl Program {
  /// The test program that an artifact holds, if it holds one.
  pub(super) fn from_artifact(
    artifact: &Artifact,
    package: &str,
  ) -> Option<Self> {
    if !artifact.profile.test {
      return None;
    }

    let kind = artifact.target.kind.first()?;

    Some(Self {
      id: program_id(package, kind, &artifact.target.name),
      path: artifact.executable.clone()?.into(),
    })
  }
}

fn program_id(package: &str, kind: &TargetKind, target: &str) -> String {
  match kind {
    TargetKind::Test => format!("{package}::{target}"),
    TargetKind::Bin | TargetKind::Example | TargetKind::Bench => {
      format!("{package}::{kind}/{target}")
    }
    _ => package.to_owned(),
  }
}

#[cfg(test)]
#[path = "tests/program.rs"]
mod tests;
