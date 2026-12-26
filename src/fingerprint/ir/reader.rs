//! Reads a module line by line.

use std::io::{BufRead, Result};

use super::items::{Constants, OpenFunction};
use super::metadata::Metadata;
use super::uncalled::CoverageMap;
use crate::fingerprint::{Definition, Hasher, Role};

/// The name of the item that holds the module-level assembly.
const MODULE_ASSEMBLY: &str = "module asm";

/// Reads the textual IR of one crate.
///
/// # Errors
///
/// Returns the error of the input.
pub(crate) fn read(mut input: impl BufRead) -> Result<Vec<Definition>> {
  let mut reader = Reader::default();
  let mut bytes = Vec::new();

  loop {
    bytes.clear();

    if input.read_until(b'\n', &mut bytes)? == 0 {
      return Ok(reader.finish());
    }

    // The check is much faster than the search for wrong bytes.
    match std::str::from_utf8(&bytes) {
      Ok(line) => reader.line(line),
      Err(_) => reader.line(&String::from_utf8_lossy(&bytes)),
    }
  }
}

#[derive(Default)]
struct Reader {
  constants: Constants,
  open: Option<OpenFunction>,
  functions: Vec<Definition>,
  assembly: Option<Hasher>,
  metadata: Metadata,
  coverage: CoverageMap,
}

impl Reader {
  fn line(&mut self, line: &str) {
    if self.open.is_some() {
      self.function_line(line);
    } else {
      self.module_line(line);
    }
  }

  fn function_line(&mut self, line: &str) {
    if line.starts_with('}') {
      let closed = self.open.take().and_then(OpenFunction::close);
      self.functions.extend(closed);
    } else if let Some(function) = &mut self.open {
      function.line(line, &mut self.constants);
    }
  }

  fn module_line(&mut self, line: &str) {
    if line.starts_with('@') {
      self.constants.add(line);
      self.coverage.add(line);
    } else if line.starts_with("define ") {
      self.open = OpenFunction::open(line, &mut self.constants);
    } else if line.starts_with('!') {
      self.metadata.add(line);
    } else if line.starts_with(MODULE_ASSEMBLY) {
      self.assembly.get_or_insert_default().write(line);
    }
  }

  fn finish(mut self) -> Vec<Definition> {
    for function in &mut self.functions {
      function.source = self.metadata.source_of(&function.symbol);
    }

    self.functions.extend(self.constants.definitions());
    self.functions.extend(self.coverage.definitions());
    self
      .functions
      .extend(self.assembly.as_ref().map(assembly_definition));
    self.functions
  }
}

/// Module-level assembly can define anything, so it belongs to every test.
fn assembly_definition(text: &Hasher) -> Definition {
  Definition {
    symbol: MODULE_ASSEMBLY.to_owned(),
    digest: text.finish(),
    references: Vec::new(),
    role: Role::Startup,
    source: None,
  }
}

#[cfg(test)]
#[path = "tests/reader.rs"]
mod tests;
