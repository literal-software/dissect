//! The globals of a module: constants, statics and vtables.

use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use super::scan::{Token, name_at_start, tokens};
use crate::fingerprint::{Definition, Digest, Hasher, Role, symbol};

/// Prefixes of the globals that the coverage and the bitcode options add.
const GENERATED: [&str; 7] = [
  "__profc_",
  "__profd_",
  "__profbm_",
  "__covrec_",
  "__llvm_",
  "llvm.",
  "rustc.embedded.",
];

/// The code of one item: its hash and the items that it refers to.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Content {
  /// The hash of the text.
  pub digest: Digest,
  /// The mangled names of the items that the text refers to.
  pub references: BTreeSet<String>,
}

/// The globals of one module, by name.
#[derive(Default)]
pub struct Constants {
  globals: HashMap<String, Global>,
  resolved: HashMap<String, Rc<Content>>,
}

struct Global {
  value: String,
  /// The name says nothing, as in `@alloc_1a2b`. The content replaces it.
  anonymous: bool,
  /// The global has a section of its own, as a constructor has.
  placed: bool,
}

impl Constants {
  /// Adds a line that defines a global.
  pub fn add(&mut self, line: &str) {
    let (name, length) = name_at_start(&line[1..]);
    let value = line[1 + length..].trim_start_matches(" = ").trim_end();

    if is_generated(name) || is_declaration(value) {
      return;
    }

    let local = value.starts_with("private") || value.starts_with("internal");
    let global = Global {
      value: value.to_owned(),
      anonymous: local && !symbol::is_mangled(name),
      placed: value.contains(", section \""),
    };

    self.globals.insert(name.to_owned(), global);
  }

  /// The content that replaces the name in a reference. `None` means that
  /// the name itself identifies the item.
  pub fn anonymous(&mut self, name: &str) -> Option<Rc<Content>> {
    let global = self.globals.get(name)?;
    global.anonymous.then(|| self.content(name))
  }

  /// The globals that have a name of their own, and those that can run code
  /// before `main`.
  pub fn definitions(&mut self) -> Vec<Definition> {
    let mut named: Vec<_> = self
      .globals
      .iter()
      .filter(|(_, global)| !global.anonymous || global.placed)
      .map(|(name, global)| (name.clone(), global.placed))
      .collect();
    named.sort_unstable();

    named
      .into_iter()
      .map(|(symbol, placed)| {
        let content = self.content(&symbol);

        Definition {
          symbol,
          digest: content.digest,
          references: content.references.iter().cloned().collect(),
          role: if placed { Role::Startup } else { Role::Silent },
          source: None,
        }
      })
      .collect()
  }

  fn content(&mut self, name: &str) -> Rc<Content> {
    if let Some(known) = self.resolved.get(name) {
      return Rc::clone(known);
    }

    // A constant that refers to itself finds this entry and stops.
    self.resolved.insert(name.to_owned(), Rc::default());

    let content = Rc::new(self.resolve(name));
    self.resolved.insert(name.to_owned(), Rc::clone(&content));
    content
  }

  fn resolve(&mut self, name: &str) -> Content {
    let value = self.globals[name].value.clone();

    if self.is_panic_location(&value) {
      return Content::default();
    }

    let mut writer = ContentWriter::default();
    writer.line(&value, self);
    writer.finish()
  }

  /// Whether the value is a `core::panic::Location`: a pointer to a file
  /// name, then the length of the name, the line and the column. These move
  /// when code above them changes, and they only appear in panic messages.
  fn is_panic_location(&self, value: &str) -> bool {
    let Some((_, fields)) = value.split_once("<{ ptr, [16 x i8] }> <{ ptr @")
    else {
      return false;
    };

    let (file, _) = name_at_start(fields);

    self.globals.get(file).is_some_and(|global| {
      global.value.contains(".rs\"") || global.value.contains(".rs\\00\"")
    })
  }
}

/// Hashes lines of IR and collects their references.
#[derive(Default)]
pub struct ContentWriter {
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
      self.hasher.field(symbol::normalize(name).as_bytes());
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

fn is_generated(name: &str) -> bool {
  GENERATED.iter().any(|prefix| name.starts_with(prefix))
}

fn is_declaration(value: &str) -> bool {
  value.starts_with("external ") || value.starts_with("extern_weak ")
}

#[cfg(test)]
#[path = "constants_tests.rs"]
mod tests;
