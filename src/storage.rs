//! Compressed files with typed content.

use std::fmt::{self, Display, Formatter};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use flate2::Compression;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use serde::Serialize;
use serde::de::DeserializeOwned;
use tempfile::NamedTempFile;

/// The mark of an error about a file whose content cannot be decoded. An error
/// without it has another cause, such as a missing permission.
#[derive(Debug)]
pub(crate) struct Damaged(pub PathBuf);

impl Display for Damaged {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{} is damaged", self.0.display())
  }
}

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
/// Returns an error when the file cannot be read. When its content cannot be
/// decoded, the error has the mark [`Damaged`].
pub(crate) fn read<T: DeserializeOwned>(path: &Path) -> Result<T> {
  let compressed = fs::read(path)
    .with_context(|| format!("cannot read {}", path.display()))?;
  let mut bytes = Vec::new();

  DeflateDecoder::new(compressed.as_slice())
    .read_to_end(&mut bytes)
    .with_context(|| Damaged(path.to_owned()))?;

  postcard::from_bytes(&bytes).with_context(|| Damaged(path.to_owned()))
}

#[cfg(test)]
#[path = "tests/storage.rs"]
mod tests;
