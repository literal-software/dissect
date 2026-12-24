//! Finds the code that a comment excludes from the selection.
//!
//! The comment stands on its own line before a function, an `impl` or a
//! `mod`, and it covers the whole item.

use std::collections::{HashMap, HashSet};
use std::ops::RangeInclusive;
use std::path::Path;

use rayon::prelude::*;

use crate::fingerprint::SourceLine;

const MARK: &str = "// dissect: ignore";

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
  let lines: Vec<_> = text.lines().collect();
  let marks = lines.iter().enumerate().filter(|(_, it)| it.trim() == MARK);

  marks
    .filter_map(|(mark, line)| {
      let end = end_of_item(&lines[mark + 1..], indentation(line))?;
      Some(mark + 1..=mark + 2 + end)
    })
    .collect()
}

/// The position of the last line of the item that comes next. rustfmt gives
/// the closing brace the indentation of the item.
fn end_of_item(lines: &[&str], item: usize) -> Option<usize> {
  let start = lines.iter().position(|it| starts_item(it.trim()))?;
  let first = lines[start].trim_end();

  if first.ends_with(['}', ';']) {
    return Some(start);
  }

  let ends = |it: &&str| indentation(it) == item && it.trim().starts_with('}');
  lines[start..].iter().position(ends).map(|end| start + end)
}

/// Comments and attributes can come before the item.
fn starts_item(line: &str) -> bool {
  !line.is_empty() && !line.starts_with("//") && !line.starts_with('#')
}

fn indentation(line: &str) -> usize {
  line.len() - line.trim_start().len()
}

#[cfg(test)]
#[path = "tests/marks.rs"]
mod tests;
