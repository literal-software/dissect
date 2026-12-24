//! The paths in the string literals of source files.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::literals::literals;

/// A longer string is a text and no path.
const LONGEST: usize = 200;

/// Paths that can name a file.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(super) struct Paths {
  /// Files and folders, as paths in the workspace.
  places: BTreeSet<String>,
  /// The ends of file paths, such as `prices.txt`.
  ends: BTreeSet<String>,
}

impl Paths {
  /// Whether a literal names the file or a folder around it.
  pub fn contains(&self, path: &str) -> bool {
    let steps = || path.match_indices('/').map(|(at, _)| at);
    let mut folders = steps().map(|at| &path[..at]);
    let mut ends = steps().map(|at| &path[at + 1..]);

    self.places.contains(path)
      || self.ends.contains(path)
      || folders.any(|folder| self.places.contains(folder))
      || ends.any(|end| self.ends.contains(end))
  }

  /// The paths in the text of a source file. `package` is the folder of its
  /// package.
  pub fn in_source(source: &str, package: &str, text: &str) -> Self {
    let mut paths = Self::default();

    for literal in literals(text) {
      if is_path(literal) {
        paths.add(source, package, literal);
      }
    }

    paths
  }

  fn add(&mut self, source: &str, package: &str, literal: &str) {
    let (start, end) = fixed_parts(literal);

    // A test runs in the folder of its package, and `include_str!` starts at
    // the file. The code can also start at the root of the workspace. A folder
    // between them is no start: `"core"` is a word, and not `crates/core`.
    let mut folder = source;

    while let Some((parent, _)) = folder.rsplit_once('/') {
      self.places.extend(place(parent, start));

      if parent == package {
        break;
      }

      folder = parent;
    }

    self.places.extend(place("", start));

    // The code can put the folder before the name of the file.
    if end
      .rsplit('/')
      .next()
      .is_some_and(|name| name.contains('.'))
    {
      self.ends.extend(place("", end));
    }
  }

  /// Adds the paths of another source file.
  pub fn append(&mut self, mut other: Self) {
    self.places.append(&mut other.places);
    self.ends.append(&mut other.ends);
  }
}

fn is_path(literal: &str) -> bool {
  let is_strange = |it: char| it.is_whitespace() || it == '\\';
  literal.len() <= LONGEST && !literal.contains(is_strange)
}

/// The folder before the first placeholder or wildcard, and the path after
/// the last one. Without them, both are the whole literal.
fn fixed_parts(literal: &str) -> (&str, &str) {
  let is_open = |it| matches!(it, '{' | '}' | '*' | '?' | '[' | ']');

  let (Some(first), Some(last)) =
    (literal.find(is_open), literal.rfind(is_open))
  else {
    return (literal, literal);
  };

  let start = literal[..first].rsplit_once('/').map_or("", |it| it.0);
  let end = literal[last + 1..].split_once('/').map_or("", |it| it.1);
  (start, end)
}

/// The path in the workspace. `None` means that it names nothing, or a place
/// outside the workspace.
fn place(folder: &str, literal: &str) -> Option<String> {
  let mut parts: Vec<_> =
    folder.split('/').filter(|it| !it.is_empty()).collect();
  let mut has_name = false;

  for part in literal.split('/') {
    match part {
      "" | "." => {}
      ".." => {
        parts.pop()?;
      }
      name => {
        has_name = true;
        parts.push(name);
      }
    }
  }

  has_name.then(|| parts.join("/"))
}

#[cfg(test)]
#[path = "tests/paths.rs"]
mod tests;
