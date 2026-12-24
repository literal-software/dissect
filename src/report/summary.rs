//! A short overview of a selection, grouped by reason.

use std::collections::HashMap;
use std::fmt::Write;

use super::{Words, count};
use crate::select::{Reason, Selection};

/// The number of reasons that an overview names.
const SHOWN: usize = 10;

/// The overview of a selection.
pub(crate) struct Summary {
  selected: usize,
  total: usize,
  /// The reasons in words, with the number of tests that have each.
  reasons: Vec<(usize, String)>,
}

impl Summary {
  /// Counts the reasons of a selection.
  pub fn new(selection: &Selection, words: Words<'_>) -> Self {
    let mut counts: HashMap<&Reason, usize> = HashMap::new();

    for reason in selection.decisions.iter().flat_map(|it| &it.reasons) {
      *counts.entry(reason).or_default() += 1;
    }

    let mut reasons: Vec<_> = counts
      .into_iter()
      .map(|(reason, tests)| (tests, words.reason(reason)))
      .collect();
    reasons.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));

    Self {
      selected: selection.selected().len(),
      total: selection.decisions.len(),
      reasons,
    }
  }

  /// The overview for a terminal.
  pub fn text(&self) -> String {
    let mut text = self.headline() + "\n";
    let width = self.reasons.first().map_or(1, |it| it.0.to_string().len());

    for (tests, reason) in self.reasons.iter().take(SHOWN) {
      let _ = writeln!(text, "  {tests:>width$}  {reason}");
    }

    self.add_rest(&mut text, "  ");
    text
  }

  /// The overview as Markdown, for the summary page of a CI run.
  pub fn markdown(&self) -> String {
    let mut text = format!("### {}\n", self.headline());

    if !self.reasons.is_empty() {
      text.push_str("\n| Tests | Reason |\n| ---: | --- |\n");
    }

    for (tests, reason) in self.reasons.iter().take(SHOWN) {
      let _ = writeln!(text, "| {tests} | `{}` |", reason.replace('|', "\\|"));
    }

    self.add_rest(&mut text, "\n");
    text
  }

  fn headline(&self) -> String {
    let total = count(self.total, "test");

    match self.selected {
      0 => format!("No change affects a test. {total} up to date"),
      selected => {
        let selected = count(selected, "test");
        let (selected, _) = selected.split_once(' ').unwrap_or_default();
        format!("{selected} of {total} to run")
      }
    }
  }

  fn add_rest(&self, text: &mut String, indent: &str) {
    if let Some(rest) = self.reasons.len().checked_sub(SHOWN + 1) {
      let _ = writeln!(text, "{indent}and {}", count(rest + 1, "more reason"));
    }
  }
}
