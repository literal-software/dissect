//! The hash and the references of a piece of IR.

use std::collections::BTreeSet;

use super::constants::{Constants, is_generated};
use crate::fingerprint::ir::tokens::{Token, tokens};
use crate::fingerprint::{Digest, symbol};

/// How the names of the coverage counters start.
const COUNTER: &str = "__profc_";

/// The code of one item: its hash and the items that it refers to.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Content {
  /// The hash of the text.
  pub digest: Digest,
  /// The mangled names of the items that the text refers to.
  pub references: BTreeSet<String>,
}

/// Hashes lines of IR and collects their references.
#[derive(Default)]
pub(super) struct ContentWriter {
  /// The text to hash. One large block is much faster than many small ones.
  text: Vec<u8>,
  references: BTreeSet<String>,
}

impl ContentWriter {
  /// Adds one line.
  pub fn line(&mut self, line: &str, constants: &mut Constants) {
    for token in tokens(line) {
      match token {
        Token::Text(text) => self.text.extend_from_slice(text),
        Token::Global(name) => self.reference(name, constants),
        Token::DebugLocation => self.remove_separator(),
      }
    }

    self.text.push(b'\n');
  }

  /// The hash and the references of all lines.
  pub fn finish(self) -> Content {
    Content {
      digest: Digest::of(&self.text),
      references: self.references,
    }
  }

  fn reference(&mut self, name: &str, constants: &mut Constants) {
    let Some(content) = constants.anonymous(name) else {
      // The name of a counter ends with the mangled name of its function.
      let plain = name.strip_prefix(COUNTER).unwrap_or(name);
      self.field(symbol::normalize(plain).as_bytes());
      self.named(name);
      return;
    };

    self.field(content.digest);
    self.references.extend(content.references.iter().cloned());
  }

  /// Removes the `, ` after an instruction or the space after a signature.
  fn remove_separator(&mut self) {
    for byte in *b" ," {
      if self.text.last() == Some(&byte) {
        self.text.pop();
      }
    }
  }

  /// Adds a field with its length, so adjacent fields cannot run together.
  fn field(&mut self, bytes: impl AsRef<[u8]>) {
    let bytes = bytes.as_ref();
    self.text.extend((bytes.len() as u64).to_le_bytes());
    self.text.extend_from_slice(bytes);
  }

  fn named(&mut self, name: &str) {
    if !is_generated(name) && !self.references.contains(name) {
      self.references.insert(name.to_owned());
    }
  }
}
