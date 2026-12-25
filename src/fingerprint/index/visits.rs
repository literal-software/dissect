//! The items that a search of the graph saw.

/// The marks of one search after another. A new search uses the memory of
/// the search before it.
pub(super) struct Visits {
  search: u32,
  seen: Vec<u32>,
}

impl Visits {
  /// The memory for a graph with this number of items.
  pub fn new(items: usize) -> Self {
    Self {
      search: 0,
      seen: vec![0; items],
    }
  }

  /// Starts a search. No item has a mark.
  pub fn start(&mut self) {
    if self.search == u32::MAX {
      self.seen.fill(0);
      self.search = 0;
    }

    self.search += 1;
  }

  /// Marks the item. Gives `false` when this search marked it before.
  pub fn mark(&mut self, item: usize) -> bool {
    let is_new = self.seen[item] != self.search;
    self.seen[item] = self.search;
    is_new
  }
}

#[cfg(test)]
#[path = "tests/visits.rs"]
mod tests;
