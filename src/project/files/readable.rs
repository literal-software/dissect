//! Which test can read which files.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::{Files, Named, Naming, has_rule};
use crate::project::Settings;
use crate::record::TestId;

/// The files that each test can read while it runs.
///
/// The rules in the settings decide. Tests with the same rules share one
/// set, so a project with thousands of tests has only a few.
pub(crate) struct Readable<'a> {
  files: &'a Files,
  settings: &'a Settings,
  compiled: &'a HashSet<String>,
  named: &'a Named,
  /// The sets by the rules that name the test.
  sets: RefCell<HashMap<Vec<bool>, Rc<Files>>>,
}

impl<'a> Readable<'a> {
  /// Prepares the sets. `compiled` holds the source files, which no test
  /// reads unless a rule says so. `named` holds the paths in their code.
  pub fn new(
    files: &'a Files,
    settings: &'a Settings,
    compiled: &'a HashSet<String>,
    named: &'a Named,
  ) -> Self {
    Self {
      files,
      settings,
      compiled,
      named,
      sets: RefCell::default(),
    }
  }

  /// The files that a change must compare for this test. Not all of them
  /// count: see [`Readable::counts`].
  pub fn by(&self, test: &str) -> Rc<Files> {
    let rules = self.settings.files.iter();
    let named: Vec<_> = rules.map(|rule| rule.tests.match_name(test)).collect();
    let mut sets = self.sets.borrow_mut();

    let set = sets.entry(named).or_insert_with_key(|named| {
      Rc::new(self.files.only(|path| self.is_readable(path, named)))
    });
    Rc::clone(set)
  }

  /// Whether a change of the file affects this test. The code decides it now,
  /// so a file that it names anew needs no other record. `ran` holds the
  /// source files that the test ran.
  pub fn counts(&self, path: &str, test: &TestId, ran: &[&str]) -> bool {
    match self.interest(path) {
      Interest::Nobody => false,
      Interest::Everybody => true,
      Interest::Naming(naming) => {
        let package = test.package();
        self.named.is_kept_for(package, path)
          || naming.iter().any(|it| it.is_reached_by(package, ran))
      }
    }
  }

  fn interest(&self, path: &str) -> Interest<'a> {
    let is_wanted = self.settings.watch.match_path(path)
      // Cargo's configuration can set variables that a test reads.
      || is_cargo_configuration(path)
      // A Rust file that no module declares is often the input of a test.
      || path.ends_with(".rs");

    if has_rule(self.settings, path) {
      Interest::Everybody
    } else if self.compiled.contains(path) {
      Interest::Nobody
    } else if is_wanted {
      Interest::Everybody
    } else {
      Interest::Naming(self.named.by(path))
    }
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

/// The tests that a change of a file concerns.
enum Interest<'a> {
  Nobody,
  /// All tests that can read the file by the rules.
  Everybody,
  /// The tests that reach one of these packages.
  Naming(Vec<Naming<'a>>),
}

fn is_cargo_configuration(path: &str) -> bool {
  let mut parts = path.rsplit('/');
  let is_file = matches!(parts.next(), Some("config.toml" | "config"));
  is_file && parts.next() == Some(".cargo")
}

#[cfg(test)]
#[path = "tests/readable.rs"]
mod tests;
