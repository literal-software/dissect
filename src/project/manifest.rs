//! The parts of a manifest that every test depends on.

use anyhow::{Context, Result};
use toml::{Table, Value};

/// The tables that name dependencies. [`Dependencies`](super::Dependencies)
/// compares them by what Cargo makes of them.
const DEPENDENCIES: [&str; 3] =
  ["dependencies", "dev-dependencies", "build-dependencies"];

/// The fields of a package that only a registry reads. No compiler option
/// and no variable of a build carries them.
const LISTING: [&str; 4] =
  ["keywords", "categories", "documentation", "publish"];

/// The content of a manifest without its dependencies, its lints, the
/// fields for a registry and the settings of this tool. Comments and layout
/// have no effect.
///
/// # Errors
///
/// Returns an error when the text is not valid TOML.
pub(super) fn build_settings(manifest: &str) -> Result<String> {
  let mut manifest: Table = manifest.parse().context("it is not valid TOML")?;
  remove_unrelated(&mut manifest);

  // Both show in the source of the package that they replace.
  manifest.remove("patch");
  manifest.remove("replace");
  manifest.remove("badges");

  for section in ["workspace", "package"] {
    if let Some(Value::Table(section)) = manifest.get_mut(section) {
      remove_unrelated(section);
      remove_own_settings(section);
      remove_listing(section);
    }
  }

  if let Some(Value::Table(targets)) = manifest.get_mut("target") {
    for (_, target) in targets.iter_mut() {
      target.as_table_mut().map(remove_unrelated);
    }
  }

  Ok(manifest.to_string())
}

fn remove_unrelated(table: &mut Table) {
  for name in DEPENDENCIES {
    table.remove(name);
  }

  table.remove("lints");
}

/// Removes the fields for a registry from a package, and from the package
/// fields that a workspace shares.
fn remove_listing(section: &mut Table) {
  for name in LISTING {
    section.remove(name);
  }

  if let Some(Value::Table(shared)) = section.get_mut("package") {
    for name in LISTING {
      shared.remove(name);
    }
  }
}

/// The selection compares the effect of these settings.
fn remove_own_settings(section: &mut Table) {
  if let Some(Value::Table(metadata)) = section.get_mut("metadata") {
    metadata.remove("dissect");
  }
}

#[cfg(test)]
#[path = "tests/manifest.rs"]
mod tests;
