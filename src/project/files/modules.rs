//! Finds the files that the source code declares with `mod`.
//!
//! rustc names only the files that it compiled. A module behind `cfg` is
//! source code too: a compiled file declares it, and no test reads it.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::relative;

/// Adds the modules that the sources declare, and those that these declare.
/// The paths are relative to the root.
pub(crate) fn add_declared(sources: &mut HashSet<String>, root: &Path) {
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

  modules_in(&text, source, root)
}

/// The files of the modules that this text of a source declares.
pub(super) fn modules_in(text: &str, source: &str, root: &Path) -> Vec<String> {
  let file = root.join(source);

  declarations(text)
    .into_iter()
    .flat_map(|it| it.places(&file))
    .filter(|path| path.is_file())
    .map(|path| relative(root, &path))
    .collect()
}

/// A module in another file.
#[derive(Debug, PartialEq, Eq)]
struct Declaration {
  /// The modules with a body around it: `a/b` for `mod a { mod b { .. } }`.
  inside: PathBuf,
  module: Module,
}

#[derive(Debug, PartialEq, Eq)]
enum Module {
  /// `mod name;`
  Name(String),
  /// `#[path = "file.rs"]`
  Path(String),
}

impl Declaration {
  /// Where the module can be. The first folder belongs to the root of a crate
  /// or a `mod.rs`, and the second one to any other file.
  fn places(&self, file: &Path) -> Vec<PathBuf> {
    let folder = file.parent().unwrap_or(Path::new(""));
    let is_inside = !self.inside.as_os_str().is_empty();

    [folder.to_owned(), file.with_extension("")]
      .iter()
      .map(|it| it.join(&self.inside))
      .enumerate()
      .flat_map(|(at, it)| match &self.module {
        Module::Name(name) => {
          vec![it.join(format!("{name}.rs")), it.join(name).join("mod.rs")]
        }
        // Without a module around it, the path starts at the file's folder.
        Module::Path(path) if at == 0 || is_inside => vec![it.join(path)],
        Module::Path(_) => Vec::new(),
      })
      .collect()
  }
}

/// Reads the declarations that have a line of their own, as rustfmt writes
/// them. The end of a body has the same indentation as its start.
fn declarations(text: &str) -> Vec<Declaration> {
  let mut found = Vec::new();
  let mut bodies: Vec<(usize, &str)> = Vec::new();

  for line in text.lines() {
    let indentation = line.len() - line.trim_start().len();
    let line = line.trim();

    if line == "}" && bodies.last().is_some_and(|it| it.0 == indentation) {
      bodies.pop();
    } else if let Some(name) = name(line, " {") {
      bodies.push((indentation, name));
    } else if let Some(module) = path(line).or_else(|| file(line)) {
      let inside = bodies.iter().map(|it| it.1).collect();
      found.push(Declaration { inside, module });
    }
  }

  found
}

fn path(line: &str) -> Option<Module> {
  let value = line.strip_prefix("#[path")?.trim_start();
  let value = value.strip_prefix('=')?.trim_start();
  let (path, _) = value.strip_prefix('"')?.split_once('"')?;
  Some(Module::Path(path.to_owned()))
}

fn file(line: &str) -> Option<Module> {
  name(line, ";").map(|name| Module::Name(name.to_owned()))
}

/// The name in a line such as `pub mod name;`, which has this end.
fn name<'a>(line: &'a str, end: &str) -> Option<&'a str> {
  let (start, name) = line.strip_suffix(end)?.rsplit_once("mod ")?;
  let start = start.trim_end();
  let is_name = name.chars().all(|it| it.is_alphanumeric() || it == '_');
  let is_public =
    start == "pub" || start.starts_with("pub(") && start.ends_with(')');

  (is_name && (start.is_empty() || is_public)).then_some(name)
}

#[cfg(test)]
#[path = "tests/modules.rs"]
mod tests;
