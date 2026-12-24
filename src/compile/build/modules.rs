//! Finds the modules that this build leaves out.
//!
//! rustc names only the files that it compiled. A module behind `cfg` is
//! source code too: a compiled file declares it, and no test reads it.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::project::relative;

/// Adds the modules that the sources declare and rustc did not compile. The
/// paths are relative to the root.
pub(super) fn add_left_out(sources: &mut HashSet<String>, root: &Path) {
  let mut todo: Vec<_> = sources.iter().cloned().collect();

  // A module that is left out can declare more of them.
  while let Some(source) = todo.pop() {
    for module in modules(&source, root) {
      if sources.insert(module.clone()) {
        todo.push(module);
      }
    }
  }
}

/// The files of the modules that one source declares.
fn modules(source: &str, root: &Path) -> Vec<String> {
  let file = root.join(source);

  // An embedded file is no Rust source. A crate from outside has a path that
  // leaves the root.
  if file.extension().is_none_or(|it| it != "rs") || source.starts_with("..") {
    return Vec::new();
  }

  let Ok(text) = std::fs::read_to_string(&file) else {
    return Vec::new();
  };

  declarations(&text)
    .into_iter()
    .flat_map(|it| it.places(&file))
    .filter(|path| path.is_file())
    .map(|path| relative(root, &path))
    .collect()
}

/// A module in another file.
#[derive(Debug, PartialEq, Eq)]
enum Declaration {
  /// `mod name;`
  Name(String),
  /// `#[path = "file.rs"]`
  Path(String),
}

impl Declaration {
  /// Where the module can be. The first two places belong to the root of a
  /// crate or a `mod.rs`, and the others to any other file.
  fn places(&self, file: &Path) -> Vec<PathBuf> {
    let folder = file.parent().unwrap_or(Path::new(""));

    match self {
      Self::Path(path) => vec![folder.join(path)],
      Self::Name(name) => [folder.to_owned(), file.with_extension("")]
        .iter()
        .flat_map(|it| {
          [it.join(format!("{name}.rs")), it.join(name).join("mod.rs")]
        })
        .collect(),
    }
  }
}

/// Reads the declarations that have a line of their own, as rustfmt writes
/// them.
fn declarations(text: &str) -> Vec<Declaration> {
  let lines = text.lines().map(str::trim);
  lines
    .filter_map(|line| path(line).or_else(|| name(line)))
    .collect()
}

fn path(line: &str) -> Option<Declaration> {
  let value = line.strip_prefix("#[path")?.trim_start();
  let value = value.strip_prefix('=')?.trim_start();
  let (path, _) = value.strip_prefix('"')?.split_once('"')?;
  Some(Declaration::Path(path.to_owned()))
}

fn name(line: &str) -> Option<Declaration> {
  let (start, name) = line.strip_suffix(';')?.rsplit_once("mod ")?;
  let start = start.trim_end();
  let is_name = name.chars().all(|it| it.is_alphanumeric() || it == '_');
  let is_public =
    start == "pub" || start.starts_with("pub(") && start.ends_with(')');

  let is_declaration = is_name && (start.is_empty() || is_public);
  is_declaration.then(|| Declaration::Name(name.to_owned()))
}

#[cfg(test)]
#[path = "tests/modules.rs"]
mod tests;
