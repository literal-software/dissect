//! Tells the code of the project from the code of its tests.

use std::collections::{BTreeSet, HashSet};
use std::path::Path;

use crate::fingerprint::{Function, SourceLine};
use crate::project::TestCode;
use crate::record::TestId;

/// The names that a module with only tests usually has.
const TEST_MODULES: [&str; 2] = ["test", "tests"];

/// Decides which functions a test is expected to run.
pub(super) struct Product<'a> {
  test_code: &'a TestCode,
  /// The path of the target folder in the workspace.
  target_folder: &'a str,
  /// The paths of the test functions and of the modules with only tests.
  test_paths: HashSet<String>,
}

impl<'a> Product<'a> {
  /// Reads the paths of the tests. A profile without line tables does not show
  /// where a function is, so the names of the tests say it too.
  pub fn new(
    test_code: &'a TestCode,
    target_folder: &'a str,
    tests: &BTreeSet<TestId>,
  ) -> Self {
    let mut test_paths = HashSet::new();

    for path in tests.iter().filter_map(function_of) {
      let module = path.rsplit_once("::").map(|it| it.0);
      test_paths.extend(module.filter(|it| has_only_tests(it)).map(Into::into));
      test_paths.insert(path);
    }

    Self {
      test_code,
      target_folder,
      test_paths,
    }
  }

  /// Whether the function is code of the project and not of its tests.
  pub fn contains(&self, function: &Function) -> bool {
    let source = function.source.as_ref();
    let is_outside =
      source.is_some_and(|it| is_outside(it, self.target_folder));
    let is_test = source.is_some_and(|it| self.test_code.contains(it));

    !is_outside && !is_test && !self.is_test_path(&function.readable)
  }

  /// Whether a path, or a path around it, belongs to the tests.
  fn is_test_path(&self, path: &str) -> bool {
    let path = path.trim_start_matches('<');
    let name = path.split("::").next().unwrap_or_default();

    let mut ends = path.match_indices("::").map(|(end, _)| end);
    self.test_code.has_crate(name)
      || self.test_paths.contains(path)
      || ends.any(|end| self.test_paths.contains(&path[..end]))
  }
}

/// The path of a test of a library or a program. A file in `tests/` is a crate
/// of its own, and `TestCode` has its name.
fn function_of(test: &TestId) -> Option<String> {
  let name = match test.program.split_once("::") {
    None => test.program.as_str(),
    Some((_, kind)) => kind.strip_prefix("bin/")?,
  };

  Some(format!("{}::{}", name.replace('-', "_"), test.name))
}

fn has_only_tests(module: &str) -> bool {
  module
    .rsplit_once("::")
    .is_some_and(|(_, name)| TEST_MODULES.contains(&name))
}

/// Whether the line is in no file of the workspace, or in a file that a build
/// script wrote.
fn is_outside(source: &SourceLine, target_folder: &str) -> bool {
  let file = Path::new(&source.file);
  file.is_absolute()
    || file.starts_with("..")
    || file.starts_with(target_folder)
}

#[cfg(test)]
#[path = "tests/product.rs"]
mod tests;
