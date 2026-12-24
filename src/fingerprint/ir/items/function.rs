//! One function while its lines are read.

use super::constants::Constants;
use super::content::ContentWriter;
use crate::fingerprint::ir::tokens::{name_at_start, without_linkage};
use crate::fingerprint::{Definition, Role};

/// The entry point that the compiler writes for a test program. It refers to
/// every test, so one new test would change it for all of them.
const TEST_ENTRY: &str = "test_main_static";

/// A function whose closing brace is not read yet.
pub(in crate::fingerprint::ir) struct OpenFunction {
  symbol: String,
  counter: String,
  counted: bool,
  is_test_entry: bool,
  content: ContentWriter,
}

impl OpenFunction {
  /// Starts at the line `define ... @name(...) {`.
  pub fn open(line: &str, constants: &mut Constants) -> Option<Self> {
    let (_, after) = line.split_once('@')?;
    let (symbol, _) = name_at_start(after);

    let mut function = Self {
      symbol: symbol.to_owned(),
      counter: format!("@__profc_{symbol}"),
      counted: false,
      is_test_entry: false,
      content: ContentWriter::default(),
    };

    let signature = without_linkage(line.trim_start_matches("define "));
    function.content.line(signature, constants);
    Some(function)
  }

  /// Adds a line of the body.
  pub fn line(&mut self, line: &str, constants: &mut Constants) {
    if line.trim_start().starts_with("#dbg_") {
      return;
    }

    // Most lines name no global, so they need no search.
    if line.as_bytes().contains(&b'@') {
      if line.contains("@llvm.dbg.") {
        return;
      }

      self.counted = self.counted || line.contains(&self.counter);
      self.is_test_entry |= line.contains(TEST_ENTRY);
    }

    self.content.line(line, constants);
  }

  /// Ends the function. The entry point of a test program gives `None`.
  pub fn close(self) -> Option<Definition> {
    if self.is_test_entry {
      return None;
    }

    let mut content = self.content.finish();
    content.references.remove(&self.symbol);

    Some(Definition {
      symbol: self.symbol,
      digest: content.digest,
      references: content.references.into_iter().collect(),
      role: if self.counted {
        Role::Counted
      } else {
        Role::Silent
      },
      source: None,
    })
  }
}
