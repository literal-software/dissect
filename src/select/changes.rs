//! The difference between a record and a build.

use crate::fingerprint::Function;
use crate::record::{Record, Snapshot, Version, VersionId};

/// How the recorded functions differ from those of the build.
pub(crate) struct Changes {
  /// By the number of the version. `None` means that it is still the same.
  causes: Vec<Option<Cause>>,
}

/// What happened to a function.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Cause {
  /// The function's own code changed.
  OwnCode,
  /// Code changed that the function reaches and that no recording shows.
  CodeItUses,
  /// The function is gone, or it has another name.
  Removed,
}

impl Changes {
  /// Compares every recorded function with the build.
  pub fn between(record: &Record, snapshot: Snapshot<'_>) -> Self {
    let causes = record
      .versions
      .all()
      .iter()
      .map(|old| cause(old, snapshot.index.by_name(&old.name)))
      .collect();

    Self { causes }
  }

  /// What happened to this version.
  pub fn cause(&self, version: VersionId) -> Option<Cause> {
    self.causes[version as usize]
  }
}

fn cause(old: &Version, new: Option<&Function>) -> Option<Cause> {
  match new {
    None => Some(Cause::Removed),
    // The record keeps the old digest, so the change counts again when the
    // comment is gone.
    Some(new) if new.ignored => None,
    Some(new) if new.digest == old.digest => None,
    Some(new) if new.own == old.own => Some(Cause::CodeItUses),
    Some(_) => Some(Cause::OwnCode),
  }
}
