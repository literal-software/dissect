//! Puts a reason into words.

use crate::fingerprint::Index;
use crate::record::{Record, Version};
use crate::select::{Cause, Reason};

/// The answer of a command that reads an empty record.
pub(super) const NO_RECORD: &str =
  "No record exists yet. `cargo dissect run` makes one\n";

/// Describes the reasons of one selection.
#[derive(Clone, Copy)]
pub(crate) struct Words<'a> {
  /// The record that was compared.
  pub record: &'a Record,
  /// The build that was compared.
  pub index: &'a Index,
}

impl<'a> Words<'a> {
  /// The reason in one line.
  pub fn reason(self, reason: &Reason) -> String {
    match reason {
      Reason::Forced => "every test was requested".to_owned(),
      Reason::Environment(parts) => format!("changed: {}", parts.join(", ")),
      Reason::New => "no result yet".to_owned(),
      Reason::Failed => "failed last time".to_owned(),
      Reason::Startup => "code that runs before main changed".to_owned(),
      Reason::File(path) => format!("{path} changed"),
      Reason::Function(version, cause) => {
        self.function(self.record.versions.get(*version), *cause)
      }
    }
  }

  /// The uncounted items that changed and that the function uses.
  pub fn changed_items(self, version: &Version) -> Vec<&'a str> {
    let Some(function) = self.index.by_name(&version.name) else {
      return Vec::new();
    };
    let is_changed = |name: &&String| {
      self.index.silent().get(*name) != self.record.silent.get(*name)
    };

    function
      .silent
      .iter()
      .filter(is_changed)
      .map(String::as_str)
      .collect()
  }

  fn function(self, version: &Version, cause: Cause) -> String {
    let name = &version.readable;

    match cause {
      Cause::Removed => format!("{name} is gone"),
      Cause::OwnCode => format!("{name} changed{}", self.place(version)),
      Cause::CodeItUses => {
        format!("code that {name} uses changed{}", self.place(version))
      }
    }
  }

  fn place(self, version: &Version) -> String {
    let function = self.index.by_name(&version.name);
    let source = function.and_then(|function| function.source.as_ref());
    source
      .map(|source| format!(" ({source})"))
      .unwrap_or_default()
  }
}

/// The line for a project whose tests all passed on this state.
pub(crate) fn up_to_date(tests: usize) -> String {
  format!("Nothing changed. {} up to date", count(tests, "test"))
}

/// A number and its noun, such as `1 test` or `4,605 tests`.
pub(crate) fn count(number: usize, noun: &str) -> String {
  let digits = number.to_string();
  let mut text = String::new();

  for (position, digit) in digits.char_indices() {
    if position > 0 && (digits.len() - position).is_multiple_of(3) {
      text.push(',');
    }

    text.push(digit);
  }

  let plural = if number == 1 { "" } else { "s" };
  format!("{text} {noun}{plural}")
}

/// A time that a person reads, such as `340 ms`, `1.2 s` or `2 min 5 s`.
pub(super) fn time(millis: u64) -> String {
  // Round before the choice of the unit, so that no text is `60.0 s`.
  let tenths = (millis + 50) / 100;
  let seconds = (millis + 500) / 1_000;
  let minutes = (millis + 30_000) / 60_000;

  if millis < 1_000 {
    format!("{millis} ms")
  } else if tenths < 600 {
    format!("{}.{} s", tenths / 10, tenths % 10)
  } else if seconds < 3_600 {
    format!("{} min {} s", seconds / 60, seconds % 60)
  } else {
    format!("{} h {} min", minutes / 60, minutes % 60)
  }
}

#[cfg(test)]
#[path = "tests/words.rs"]
mod tests;
