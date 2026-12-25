//! A short content hash.

use std::fmt;

use serde::{Deserialize, Serialize};

const LENGTH: usize = 16;

/// The first 128 bits of a BLAKE3 hash.
#[derive(
  Clone,
  Copy,
  Default,
  PartialEq,
  Eq,
  PartialOrd,
  Ord,
  Hash,
  Serialize,
  Deserialize,
)]
pub(crate) struct Digest([u8; LENGTH]);

impl Digest {
  /// Hashes one block of bytes.
  pub fn of(bytes: impl AsRef<[u8]>) -> Self {
    let mut hasher = Hasher::default();
    hasher.write(bytes);
    hasher.finish()
  }

  /// Hashes a set of digests. The order of the digests has no effect.
  pub fn of_set(digests: impl IntoIterator<Item = Self>) -> Self {
    let mut sorted: Vec<_> = digests.into_iter().collect();
    sorted.sort_unstable();
    sorted.dedup();

    let mut hasher = Hasher::default();

    for digest in &sorted {
      hasher.write(digest.0);
    }

    hasher.finish()
  }

  /// The start of the text. It is long enough to tell a few builds apart.
  pub fn short(self) -> String {
    self.to_string()[..16].to_owned()
  }
}

impl AsRef<[u8]> for Digest {
  fn as_ref(&self) -> &[u8] {
    &self.0
  }
}

impl fmt::Display for Digest {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    for byte in self.0 {
      write!(formatter, "{byte:02x}")?;
    }

    Ok(())
  }
}

impl fmt::Debug for Digest {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(formatter, "Digest({self})")
  }
}

/// Builds a [`Digest`] from several parts.
#[derive(Default)]
pub(crate) struct Hasher(blake3::Hasher);

impl Hasher {
  /// Adds bytes. Two adjacent writes are equal to one joined write.
  pub fn write(&mut self, bytes: impl AsRef<[u8]>) {
    self.0.update(bytes.as_ref());
  }

  /// Adds a field with its length, so adjacent fields cannot run together.
  pub fn field(&mut self, bytes: impl AsRef<[u8]>) {
    let bytes = bytes.as_ref();
    self.write((bytes.len() as u64).to_le_bytes());
    self.write(bytes);
  }

  /// The digest of everything that was written.
  pub fn finish(&self) -> Digest {
    let mut short = [0; LENGTH];
    short.copy_from_slice(&self.0.finalize().as_bytes()[..LENGTH]);
    Digest(short)
  }
}
