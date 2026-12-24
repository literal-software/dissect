//! Compressed files with typed content.

use std::fs;
use std::io::{Read, Write};
use std::path::Path;

use anyhow::{Context, Result};
use flate2::Compression;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use serde::Serialize;
use serde::de::DeserializeOwned;
use tempfile::NamedTempFile;

/// Writes the value. Another process sees the old file or the new one, and
/// never a part of it.
///
/// # Errors
///
/// Returns an error when the file cannot be written.
pub(crate) fn write(path: &Path, value: &impl Serialize) -> Result<()> {
  let folder = path.parent().context("the path has no folder")?;
  fs::create_dir_all(folder)
    .with_context(|| format!("cannot create {}", folder.display()))?;

  let bytes = postcard::to_stdvec(value)?;
  let mut encoder =
    DeflateEncoder::new(NamedTempFile::new_in(folder)?, Compression::fast());
  encoder.write_all(&bytes)?;

  encoder
    .finish()?
    .persist(path)
    .with_context(|| format!("cannot write {}", path.display()))?;
  Ok(())
}

/// Reads a value that [`write()`] wrote.
///
/// # Errors
///
/// Returns an error when the file is missing or damaged.
pub(crate) fn read<T: DeserializeOwned>(path: &Path) -> Result<T> {
  let file = fs::File::open(path)
    .with_context(|| format!("cannot open {}", path.display()))?;
  let mut bytes = Vec::new();

  DeflateDecoder::new(file)
    .read_to_end(&mut bytes)
    .with_context(|| format!("{} is damaged", path.display()))?;

  postcard::from_bytes(&bytes)
    .with_context(|| format!("{} is damaged", path.display()))
}

#[cfg(test)]
#[path = "tests/storage.rs"]
mod tests;
