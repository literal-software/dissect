//! What one compiled crate contains.

mod names;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::Digest;
pub(crate) use names::Names;

/// The items of one compiled crate and the files it was compiled from.
///
/// The summary has each name once. An item gives a name by its number: the
/// names that the crate defines come first, then the other names that its
/// code refers to.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Summary {
  /// The name of the compiled unit, to find it in the messages of Cargo.
  pub unit: String,
  /// The source files, as rustc names them in its dependency file.
  pub sources: Vec<String>,
  /// How long the compiler worked on it, in milliseconds.
  pub millis: u64,
  /// The functions without code. They are no items, because they change the
  /// digest of nothing.
  pub uncalled: Vec<Uncalled>,
  defined: Names,
  others: Names,
  items: Vec<Item>,
  /// The references of all items, one item after the other.
  references: Vec<u32>,
}

/// A function for which the compiler wrote no code, because nothing in its
/// crate calls it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Uncalled {
  /// The mangled name.
  pub symbol: String,
  /// Where the source of the function starts.
  pub source: Option<SourceLine>,
}

/// One function or static of a summary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Item {
  /// The number of its mangled name.
  pub name: u32,
  /// The hash of the code, with the content of each constant that it uses.
  pub digest: Digest,
  /// How a change of the item reaches a test.
  pub role: Role,
  /// Where the source of the function starts.
  pub source: Option<SourceLine>,
  /// Where its references end in the list of all references.
  end: u32,
}

impl Summary {
  /// Numbers the names of the definitions.
  pub fn new(
    unit: String,
    definitions: &[Definition],
    sources: Vec<String>,
    millis: u64,
  ) -> Self {
    let mut summary = Self {
      unit,
      sources,
      millis,
      ..Self::default()
    };
    let mut numbers = HashMap::with_capacity(definitions.len());
    let has_code = |it: &&Definition| it.role != Role::Uncalled;

    for definition in definitions.iter().filter(has_code) {
      let symbol = definition.symbol.as_str();
      numbers
        .entry(symbol)
        .or_insert_with(|| summary.defined.push(symbol));
    }

    for definition in definitions {
      if definition.role == Role::Uncalled {
        summary.uncalled.push(Uncalled {
          symbol: definition.symbol.clone(),
          source: definition.source.clone(),
        });
      } else {
        summary.add(definition, &mut numbers);
      }
    }

    summary
  }

  /// A summary that has only definitions.
  pub fn of(definitions: &[Definition]) -> Self {
    Self::new(String::new(), definitions, Vec::new(), 0)
  }

  fn add<'a>(
    &mut self,
    definition: &'a Definition,
    numbers: &mut HashMap<&'a str, u32>,
  ) {
    for name in &definition.references {
      let name = name.as_str();
      let number = *numbers
        .entry(name)
        .or_insert_with(|| self.defined.len() + self.others.push(name));
      self.references.push(number);
    }

    self.items.push(Item {
      name: numbers[definition.symbol.as_str()],
      digest: definition.digest,
      role: definition.role,
      source: definition.source.clone(),
      end: size(self.references.len()),
    });
  }

  /// The functions and the statics.
  pub fn items(&self) -> &[Item] {
    &self.items
  }

  /// The numbers of the names that the code of an item refers to.
  pub fn references(&self, item: usize) -> &[u32] {
    let start = item.checked_sub(1).map_or(0, |it| self.items[it].end);
    &self.references[start as usize..self.items[item].end as usize]
  }

  /// Whether the crate defines the name with this number.
  pub fn defines(&self, number: u32) -> bool {
    number < self.defined.len()
  }

  /// The name with this number.
  pub fn name(&self, number: u32) -> &str {
    match number.checked_sub(self.defined.len()) {
      Some(other) => self.others.get(other),
      None => self.defined.get(number),
    }
  }

  /// How many names the crate defines. They have the first numbers.
  #[cfg(test)]
  pub fn defined(&self) -> u32 {
    self.defined.len()
  }

  /// How many names the summary has.
  pub fn names(&self) -> u32 {
    self.defined.len() + self.others.len()
  }

  /// Gives up all but the names that the crate defines.
  pub fn into_defined(self) -> Names {
    self.defined
  }

  /// Whether each number is the number of a name or of a reference. A file
  /// that is damaged can give other numbers.
  pub fn is_sound(&self) -> bool {
    let mut start = 0;

    for item in &self.items {
      if item.end < start || !self.defines(item.name) {
        return false;
      }

      start = item.end;
    }

    let names = self.names();
    self.defined.is_sound()
      && self.others.is_sound()
      && start as usize <= self.references.len()
      && self.references.iter().all(|number| *number < names)
  }
}

fn size(length: usize) -> u32 {
  u32::try_from(length).expect("a crate has fewer than four billion references")
}

/// One compiled function or static, as the reader of the IR finds it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Definition {
  /// The mangled name.
  pub symbol: String,
  /// The hash of the code, with the content of each constant that it uses.
  pub digest: Digest,
  /// The mangled names of the items that the code refers to.
  pub references: Vec<String>,
  /// How a change of the item reaches a test.
  pub role: Role,
  /// Where the source of the function starts.
  pub source: Option<SourceLine>,
}

/// How a change of an item reaches a test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Role {
  /// Coverage counts each run of the function.
  Counted,
  /// Nothing counts a run: derived code, code of a dependency, a static.
  Silent,
  /// The code can run before `main`, so it belongs to every test.
  Startup,
  /// The function has no code, because nothing in its crate calls it. A
  /// summary keeps it apart from its items.
  Uncalled,
}

/// A line of a source file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SourceLine {
  /// The path, relative to the workspace.
  pub file: String,
  /// The line number, from 1.
  pub line: u32,
}

impl std::fmt::Display for SourceLine {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(formatter, "{}:{}", self.file, self.line)
  }
}

#[cfg(test)]
#[path = "tests/summary.rs"]
mod tests;
