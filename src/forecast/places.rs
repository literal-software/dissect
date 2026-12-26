//! Finds the source file of a function from its name.
//!
//! A build without debug information does not say where a function is. The
//! path of a module follows the path of its file, except after `#[path]`.

use std::collections::HashMap;

use crate::record::{Passed, Record};

/// The source files by the path of their module, such as `shop::cart`.
pub(super) struct Places<'a>(HashMap<String, &'a str>);

impl<'a> Places<'a> {
  /// Names the module of each file. A crate is its first file and its name.
  pub fn new(
    crates: &[(String, String)],
    files: impl Iterator<Item = &'a str>,
  ) -> Self {
    let modules = files.flat_map(|file| {
      let names = crates.iter().filter_map(move |it| module(it, file));
      names.map(move |name| (name, file))
    });

    Self(modules.collect())
  }

  /// The file with the innermost module of a readable path. An `impl` block
  /// has its type at the start: `<shop::cart::Cart as Display>::fmt`.
  pub fn file_of(&self, function: &str) -> Option<&'a str> {
    let is_mark = |it: char| !it.is_alphanumeric() && it != '_';
    let path = function.trim_start_matches(is_mark);
    let end = path.find(|it| is_mark(it) && it != ':');
    let mut path = &path[..end.unwrap_or(path.len())];

    loop {
      if let Some(file) = self.0.get(path) {
        return Some(file);
      }

      path = path.rsplit_once("::")?.0;
    }
  }
}

/// The source file of each version in a record, where the name shows it.
pub(super) struct RanFiles<'a>(Vec<Option<&'a str>>);

impl<'a> RanFiles<'a> {
  /// Finds the file of each version.
  pub fn new(record: &'a Record, crates: &[(String, String)]) -> Self {
    let places = Places::new(crates, record.compiled.paths());
    let versions = record.versions.all().iter();
    Self(versions.map(|it| places.file_of(&it.readable)).collect())
  }

  /// The source files of the functions that a test ran.
  pub fn of(&self, passed: &Passed) -> Vec<&'a str> {
    let functions = passed.functions.iter();
    let mut files: Vec<_> =
      functions.filter_map(|it| self.0[*it as usize]).collect();

    files.sort_unstable();
    files.dedup();
    files
  }
}

/// The path of the module that a file has in a crate.
fn module((root, name): &(String, String), file: &str) -> Option<String> {
  if file == root {
    return Some(name.clone());
  }

  let (folder, _) = root.rsplit_once('/').unwrap_or_default();
  let inside = file.strip_prefix(folder)?.trim_start_matches('/');
  let inside = inside.strip_suffix(".rs")?;
  let inside = inside.strip_suffix("/mod").unwrap_or(inside);
  Some(format!("{name}::{}", inside.replace('/', "::")))
}

#[cfg(test)]
#[path = "tests/places.rs"]
mod tests;
