//! Finds the code that a comment excludes from the selection.
//!
//! The comment stands on its own line before a function, an `impl` or a
//! `mod`, and it covers the whole item.

use std::collections::{HashMap, HashSet};
use std::ops::RangeInclusive;
use std::path::Path;

use rayon::prelude::*;

use crate::fingerprint::SourceLine;
use crate::project::{MARK, items_after};

/// The marked lines of the source files.
#[derive(Debug, Default)]
pub(super) struct Marks(HashMap<String, Vec<RangeInclusive<usize>>>);

impl Marks {
  /// Reads the comments in the source files, relative to the root. A file
  /// that cannot be read has none.
  pub fn read(root: &Path, sources: &HashSet<String>) -> Self {
    let marked = sources
      .par_iter()
      .filter(|source| source.ends_with(".rs"))
      .filter_map(|source| {
        let text = std::fs::read_to_string(root.join(source)).ok()?;
        let items = marked_items(&text);
        (!items.is_empty()).then(|| (source.clone(), items))
      });

    Self(marked.collect())
  }

  /// Whether a marked item contains the line.
  pub fn contain(&self, source: &SourceLine) -> bool {
    let items = self.0.get(&source.file).into_iter().flatten();
    let line = source.line as usize;
    items.into_iter().any(|lines| lines.contains(&line))
  }
}

/// The lines of the marked items, from 1.
fn marked_items(text: &str) -> Vec<RangeInclusive<usize>> {
  items_after(text, |line| line == MARK)
}

#[cfg(test)]
#[path = "tests/marks.rs"]
mod tests;
