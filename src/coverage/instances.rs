//! Every function that a build has or leaves out.

use std::collections::HashSet;

use super::path::{of_trait, without_arguments, without_function_arguments};
use crate::fingerprint::{Function, Index};

/// The compiled functions, and those that no crate of the build calls.
///
/// A library has no code for a generic function, but a crate that uses the
/// library can have it. The compiled instance then stands for the function.
/// The compiler runs the functions of a macro crate, so those that no code
/// calls are left out.
pub(super) fn instances<'a>(
  index: &'a Index,
  macro_crates: &HashSet<String>,
) -> impl Iterator<Item = &'a Function> {
  let compiled = index.functions();
  let known = Known::read(compiled);
  let is_macro = |path: &str| {
    let name = path.trim_start_matches('<').split("::").next();
    name.is_some_and(|name| macro_crates.contains(name))
  };

  let uncalled: Vec<_> = index
    .uncalled()
    .iter()
    .filter(|it| !known.contains(&it.readable) && !is_macro(&it.readable))
    .collect();
  compiled.iter().chain(uncalled)
}

/// The paths of the compiled functions.
struct Known {
  paths: HashSet<String>,
  /// The paths of those without a line. With a line, the entries of one
  /// function meet there. Without it, the path is all that joins the method of
  /// a generic type or a trait with its instances.
  without_line: HashSet<String>,
}

impl Known {
  fn read(compiled: &[Function]) -> Self {
    let paths = compiled.iter().map(|it| it.readable.as_str());
    let without_line = compiled.iter().filter(|it| it.source.is_none());

    Self {
      paths: paths.map(without_function_arguments).collect(),
      without_line: without_line
        .map(|it| it.readable.as_str())
        .flat_map(|path| [without_arguments(path), of_trait(path)])
        .collect(),
    }
  }

  fn contains(&self, path: &str) -> bool {
    self.paths.contains(&without_function_arguments(path))
      || self.without_line.contains(&without_arguments(path))
  }
}
