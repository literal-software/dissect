//! Gives a crate the same identity in every build.
//!
//! Cargo passes `-C metadata`, which covers the versions and the features of
//! all dependencies. rustc puts it into each `TypeId`, so another version of
//! one dependency would seem to change code all over the workspace.

use std::ffi::{OsStr, OsString};

use crate::fingerprint::Hasher;

const METADATA: &str = "metadata=";

/// The arguments with a `metadata` that covers only the package and whether
/// the crate has tests. Two crates of one program still differ: rustc adds
/// the name of the crate, and a workspace has each package name once.
pub(super) fn with_stable_id(
  arguments: &[OsString],
  package: &OsStr,
) -> Vec<OsString> {
  let is_test = arguments.iter().any(|it| it == "--test");
  let mut hasher = Hasher::default();
  hasher.field(package.as_encoded_bytes());
  hasher.field([u8::from(is_test)]);

  let id = format!("{METADATA}{}", hasher.finish());
  let is_metadata =
    |it: &OsString| it.to_str().is_some_and(|it| it.starts_with(METADATA));

  let replace = |it: &OsString| {
    if is_metadata(it) {
      OsString::from(&id)
    } else {
      it.clone()
    }
  };
  arguments.iter().map(replace).collect()
}

#[cfg(test)]
#[path = "tests/crate_id.rs"]
mod tests;
