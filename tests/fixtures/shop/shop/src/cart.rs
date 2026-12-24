use std::sync::LazyLock;

/// The highest number of items in a cart.
pub const LIMIT: usize = 3;

/// The discount for each number of items.
pub static DISCOUNTS: [u32; 4] = [0, 0, 5, 10];

static GREETING: LazyLock<String> = LazyLock::new(|| "Hello".to_owned());

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
  pub label: String,
  pub price: u32,
}

#[derive(Default)]
pub struct Cart {
  items: Vec<Item>,
}

impl Cart {
  pub fn add(&mut self, item: Item) -> bool {
    let fits = self.items.len() < LIMIT;

    if fits {
      self.items.push(item);
    }

    fits
  }

  pub fn total(&self) -> u32 {
    self.items.iter().map(|item| item.price).sum()
  }

  pub fn discount(&self) -> u32 {
    DISCOUNTS[self.items.len()]
  }
}

pub fn largest<T: PartialOrd + Copy>(values: &[T]) -> T {
  let mut found = values[0];

  for value in values {
    if *value > found {
      found = *value;
    }
  }

  found
}

pub fn greeting() -> &'static str {
  &GREETING
}
