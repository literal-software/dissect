use std::cell::Cell;

use crate::cart::Item;

include!(concat!(env!("OUT_DIR"), "/currency.rs"));

macro_rules! line {
  ($label:expr, $price:expr) => {
    format!("{}: {}", $label, $price)
  };
}

thread_local! {
  pub static CLOSED: Cell<u32> = const { Cell::new(0) };
}

pub struct Printer;

impl Drop for Printer {
  fn drop(&mut self) {
    CLOSED.set(CLOSED.get() + 1);
  }
}

pub fn heading() -> &'static str {
  labels::heading!()
}

pub fn footer() -> &'static str {
  include_str!("footer.txt").trim()
}

pub fn row(item: &Item) -> String {
  line!(item.label, item.price)
}

pub fn describe(item: &Item) -> String {
  format!("{item:?}")
}
