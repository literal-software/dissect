//! Which test can read which files.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::Files;
use crate::project::Settings;

/// The files that each test can read while it runs.
///
/// The rules in the settings decide. Tests with the same rules share one
/// set, so a project with thousands of tests has only a few.
pub(crate) struct Readable<'a> {
  files: &'a Files,
  settings: &'a Settings,
  compiled: &'a HashSet<String>,
  /// The sets by the rules that name the test.
  sets: RefCell<HashMap<Vec<bool>, Rc<Files>>>,
}

impl<'a> Readable<'a> {
  /// Prepares the sets. `compiled` holds the source files, which no test
  /// reads unless a rule says so.
  pub fn new(
    files: &'a Files,
    settings: &'a Settings,
    compiled: &'a HashSet<String>,
  ) -> Self {
    Self {
      files,
      settings,
      compiled,
      sets: RefCell::default(),
    }
  }

  /// The files that this test can read.
  pub fn by(&self, test: &str) -> Rc<Files> {
    let rules = self.settings.files.iter();
    let named: Vec<_> = rules.map(|rule| rule.tests.match_name(test)).collect();
    let mut sets = self.sets.borrow_mut();

    let set = sets.entry(named).or_insert_with_key(|named| {
      Rc::new(self.files.only(|path| self.is_readable(path, named)))
    });
    Rc::clone(set)
  }

  /// Whether a test with these rules can read the file. A file without a
  /// rule belongs to every test.
  fn is_readable(&self, path: &str, named: &[bool]) -> bool {
    let rules = self.settings.files.iter().zip(named);
    let mut naming = rules
      .filter(|(rule, _)| rule.paths.match_path(path))
      .map(|(_, named)| *named)
      .peekable();

    if naming.peek().is_none() {
      return !self.compiled.contains(path);
    }

    naming.any(|named| named)
  }
}

#[cfg(test)]
#[path = "tests/readable.rs"]
mod tests;
