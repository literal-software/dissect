//! The names of a crate in one text.

use serde::{Deserialize, Serialize};

/// Names in one text, one after the other. A build has millions of names,
/// and one text takes one piece of memory.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Names {
  text: String,
  /// Where each name ends in the text.
  ends: Vec<u32>,
}

impl Names {
  /// Adds a name and returns its number.
  pub fn push(&mut self, name: &str) -> u32 {
    let number = self.len();
    self.text.push_str(name);
    self.ends.push(as_number(self.text.len()));
    number
  }

  /// How many names it has.
  pub fn len(&self) -> u32 {
    as_number(self.ends.len())
  }

  /// The name with this number.
  pub fn get(&self, number: u32) -> &str {
    let at = number as usize;
    let start = at.checked_sub(1).map_or(0, |before| self.ends[before]);
    &self.text[start as usize..self.ends[at] as usize]
  }

  /// Whether each name ends at a place in the text, in rising order. A file
  /// that is damaged can give other numbers.
  pub fn is_sound(&self) -> bool {
    let mut start = 0;

    for end in &self.ends {
      let end = *end as usize;

      if end < start || !self.text.is_char_boundary(end) {
        return false;
      }

      start = end;
    }

    start == self.text.len()
  }
}

fn as_number(size: usize) -> u32 {
  u32::try_from(size).expect("the names of a crate take less than 4 GiB")
}

#[cfg(test)]
#[path = "tests/names.rs"]
mod tests;
