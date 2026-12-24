//! Libraries in other languages.

use std::fs;

use anyhow::Result;
use cargo_metadata::BuildScript;

use crate::fingerprint::{Definition, Digest, Role};

/// The libraries that a build script compiled, for example from C. Nothing
/// records which test runs their code, so they count for every test.
pub(super) fn native_library(
  script: &BuildScript,
) -> Result<Option<Definition>> {
  if script.linked_libs.is_empty() {
    return Ok(None);
  }

  let mut digests = Vec::new();

  for entry in fs::read_dir(&script.out_dir)? {
    let path = entry?.path();
    let extension = path.extension().and_then(|it| it.to_str());

    if matches!(extension, Some("a" | "so" | "dylib" | "lib" | "dll")) {
      digests.push(Digest::of(fs::read(path)?));
    }
  }

  Ok(Some(Definition {
    symbol: format!("native code of {}", script.package_id),
    digest: Digest::of_set(digests),
    references: Vec::new(),
    role: Role::Startup,
    source: None,
  }))
}
