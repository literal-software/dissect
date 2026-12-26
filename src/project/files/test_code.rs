//! Finds the source code that only tests contain.
//!
//! It is in the folders of the tests, the benches and the examples, and in the
//! items and the modules behind `#[cfg(test)]`.

use std::collections::{HashMap, HashSet};
use std::ops::RangeInclusive;
use std::path::Path;

use rayon::prelude::*;

use super::items::items_after;
use super::modules::{add_declared, modules_in};
use crate::fingerprint::SourceLine;
use crate::project::Workspace;

/// The source code of the tests.
#[derive(Debug, Default)]
pub(crate) struct TestCode {
  /// The files without other code.
  files: HashSet<String>,
  /// The lines of test code in the files of a library or a program.
  items: HashMap<String, Vec<RangeInclusive<usize>>>,
  /// The names of the crates without other code.
  crates: HashSet<String>,
}

impl TestCode {
  /// Reads the source files of the workspace.
  pub fn read(workspace: &Workspace, sources: &HashSet<String>) -> Self {
    let (beside, others): (HashSet<_>, HashSet<_>) = sources
      .iter()
      .cloned()
      .partition(|path| workspace.is_beside_library(path));
    let behind_cfg = Self::behind_cfg(&workspace.root, &others);

    Self {
      files: beside.into_iter().chain(behind_cfg.files).collect(),
      crates: workspace.test_crates(),
      ..behind_cfg
    }
  }

  /// Finds the code behind `#[cfg(test)]`. A file that cannot be read has
  /// none.
  fn behind_cfg(root: &Path, sources: &HashSet<String>) -> Self {
    let found: Vec<_> = sources
      .par_iter()
      .filter(|source| source.ends_with(".rs"))
      .filter_map(|source| {
        let text = std::fs::read_to_string(root.join(source)).ok()?;
        let items = items_after(&text, is_test_attribute);
        let files = files_of(&items, &text, source, root);
        (!items.is_empty()).then(|| (source.clone(), items, files))
      })
      .collect();

    let mut code = Self::default();

    for (source, items, files) in found {
      code.items.insert(source, items);
      code.files.extend(files);
    }

    // The modules of the tests can declare more modules.
    add_declared(&mut code.files, root);
    code
  }

  /// Whether the line belongs to the tests.
  pub fn contains(&self, source: &SourceLine) -> bool {
    let line = source.line as usize;
    let mut items = self.items.get(&source.file).into_iter().flatten();

    self.files.contains(&source.file) || items.any(|it| it.contains(&line))
  }

  /// Whether the crate has only tests, benches or examples.
  pub fn has_crate(&self, name: &str) -> bool {
    self.crates.contains(name)
  }
}

fn is_test_attribute(line: &str) -> bool {
  line == "#[cfg(test)]" || line.starts_with("#[cfg(all(test,")
}

/// The files of the modules that only these items declare.
fn files_of(
  items: &[RangeInclusive<usize>],
  text: &str,
  source: &str,
  root: &Path,
) -> Vec<String> {
  if items.is_empty() {
    return Vec::new();
  }

  let is_test = |line: usize| items.iter().any(|it| it.contains(&line));
  let lines = text.lines().enumerate();
  let rest: Vec<_> = lines
    .map(|(at, line)| if is_test(at + 1) { "" } else { line })
    .collect();
  let used = modules_in(&rest.join("\n"), source, root);

  let mut files = modules_in(text, source, root);
  files.retain(|file| !used.contains(file));
  files
}

#[cfg(test)]
#[path = "tests/test_code.rs"]
mod tests;
