//! Explains the decision for one test in full.

use std::fmt::Write;

use super::{Words, count};
use crate::record::TestId;
use crate::select::{Cause, Decision, Reason};

/// Says why a test runs, or why it does not.
pub(crate) fn explanation(decision: &Decision, words: Words<'_>) -> String {
  let mut text = format!("{}\n", decision.test);

  if decision.is_selected() {
    text.push_str("  selected:\n");
  } else {
    let _ = writeln!(text, "  skipped: {}", unchanged(&decision.test, words));
  }

  for reason in &decision.reasons {
    let _ = writeln!(text, "    {}", words.reason(reason));
    add_changed_items(&mut text, reason, words);
  }

  text
}

/// What was compared for a test that does not run.
fn unchanged(test: &TestId, words: Words<'_>) -> String {
  let entry = words.record.entry(test);
  let passed = entry.and_then(|entry| entry.passed.as_ref());
  let functions = passed.map_or(0, |passed| passed.functions.len());
  let functions = count(functions, "function");
  format!("it ran {functions}, and none of them changed since it passed")
}

/// Names the changed code when only code that a function uses changed.
fn add_changed_items(text: &mut String, reason: &Reason, words: Words<'_>) {
  if let Reason::Function(version, Cause::CodeItUses) = reason {
    let version = words.record.versions.get(*version);

    for item in words.changed_items(version) {
      let _ = writeln!(text, "      {item}");
    }
  }
}
