//! The globals of a module: constants, statics and vtables.

use std::collections::HashMap;
use std::rc::Rc;

use super::content::{Content, ContentWriter};
use crate::fingerprint::ir::tokens::{name_at_start, without_linkage};
use crate::fingerprint::{Definition, Role, symbol};

/// The global that names the scripts for a debugger. Some platforms get it
/// with each kind of debug information, and it has a section of its own.
const DEBUGGER_SCRIPTS: &str = "__rustc_debug_gdb_scripts_section__";

/// Prefixes of the globals that the coverage, the bitcode and the debug
/// options add.
const GENERATED: [&str; 8] = [
  "__profc_",
  "__profd_",
  "__profbm_",
  "__covrec_",
  "__llvm_",
  "llvm.",
  "rustc.embedded.",
  DEBUGGER_SCRIPTS,
];

/// The start of a panic position, up to the name of its file. The type comes
/// first, so a larger constant does not match.
const PANIC_POSITION: &str =
  "unnamed_addr constant <{ ptr, [16 x i8] }> <{ ptr @";

/// The globals of one module, by name.
#[derive(Default)]
pub(in crate::fingerprint::ir) struct Constants {
  globals: HashMap<String, Global>,
  resolved: HashMap<String, Rc<Content>>,
}

struct Global {
  value: String,
  /// The name says nothing, as in `@alloc_1a2b`. The content replaces it.
  anonymous: bool,
  /// The compiler made the global for a value without a name. A `static` is
  /// never `private`, also when its symbol is not mangled.
  unnamed: bool,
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
      value: without_linkage(value).to_owned(),
      anonymous: local && !symbol::is_mangled(name),
      unnamed: value.starts_with("private unnamed_addr "),
      placed: value.contains(", section \""),
    };

    self.globals.insert(name.to_owned(), global);
  }

  /// The content that replaces the name in a reference. `None` means that
  /// the name itself identifies the item.
  pub(super) fn anonymous(&mut self, name: &str) -> Option<Rc<Content>> {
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
    if self.is_panic_position(&self.globals[name]) {
      return Content::default();
    }

    let value = self.globals[name].value.clone();
    let mut writer = ContentWriter::default();
    writer.line(&value, self);
    writer.finish()
  }

  /// Whether the global is a `core::panic::Location`: a pointer to a file
  /// name, then the length of the name, the line and the column. These move
  /// when code above them changes, and they only appear in panic messages.
  ///
  /// A `const` with the same layout and a file name looks the same.
  fn is_panic_position(&self, global: &Global) -> bool {
    if !global.unnamed {
      return false;
    }

    let Some(fields) = global.value.strip_prefix(PANIC_POSITION) else {
      return false;
    };

    let (file, _) = name_at_start(fields);

    self.globals.get(file).is_some_and(|global| {
      global.value.contains(".rs\"") || global.value.contains(".rs\\00\"")
    })
  }
}

/// Whether an option of the build added the global.
pub(super) fn is_generated(name: &str) -> bool {
  GENERATED.iter().any(|prefix| name.starts_with(prefix))
}

fn is_declaration(value: &str) -> bool {
  value.starts_with("external ") || value.starts_with("extern_weak ")
}

#[cfg(test)]
#[path = "tests/constants.rs"]
mod tests;
