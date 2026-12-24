//! The hash and the references of a piece of IR.

use std::collections::BTreeSet;

use super::constants::{Constants, is_generated};
use crate::fingerprint::ir::tokens::{Token, tokens};
use crate::fingerprint::{Digest, Hasher, symbol};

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
  hasher: Hasher,
  references: BTreeSet<String>,
}

impl ContentWriter {
  /// Adds one line.
  pub fn line(&mut self, line: &str, constants: &mut Constants) {
    for token in tokens(line) {
      match token {
        Token::Text(text) => self.hasher.write(text),
        Token::Global(name) => self.reference(name, constants),
      }
    }

    self.hasher.write("\n");
  }

  /// The hash and the references of all lines.
  pub fn finish(self) -> Content {
    Content {
      digest: self.hasher.finish(),
      references: self.references,
    }
  }

  fn reference(&mut self, name: &str, constants: &mut Constants) {
    let Some(content) = constants.anonymous(name) else {
      // The name of a counter ends with the mangled name of its function.
      let plain = name.strip_prefix(COUNTER).unwrap_or(name);
      self.hasher.field(symbol::normalize(plain).as_bytes());
      self.named(name);
      return;
    };

    self.hasher.field(content.digest);
    self.references.extend(content.references.iter().cloned());
  }

  fn named(&mut self, name: &str) {
    if !is_generated(name) && !self.references.contains(name) {
      self.references.insert(name.to_owned());
    }
  }
}
