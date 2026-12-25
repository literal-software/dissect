use super::*;

const FILES: [&str; 5] = [
  "shop/src/lib.rs",
  "shop/src/cart.rs",
  "shop/src/cart/price.rs",
  "shop/src/stock/mod.rs",
  "shop/tests/api.rs",
];

fn file_of(function: &str) -> Option<&'static str> {
  let crates = [("shop/src/lib.rs", "shop"), ("shop/tests/api.rs", "api")];
  let crates = crates.map(|(file, name)| (file.to_owned(), name.to_owned()));
  Places::new(&crates, FILES.into_iter()).file_of(function)
}

#[test]
fn the_innermost_module_names_the_file() {
  assert_eq!(file_of("shop::open"), Some("shop/src/lib.rs"));
  assert_eq!(file_of("shop::cart::total"), Some("shop/src/cart.rs"));
  assert_eq!(file_of("shop::cart::price::round"), Some(FILES[2]));
  assert_eq!(file_of("shop::stock::count"), Some("shop/src/stock/mod.rs"));
  assert_eq!(file_of("api::orders::accepts"), Some("shop/tests/api.rs"));
}

#[test]
fn an_impl_block_belongs_to_the_module_of_its_type() {
  let function = "<shop::cart::Cart as core::fmt::Display>::fmt";
  assert_eq!(file_of(function), Some("shop/src/cart.rs"));
  assert_eq!(file_of("<&shop::stock::Item>::name"), Some(FILES[3]));
}

#[test]
fn code_from_outside_has_no_file() {
  assert_eq!(file_of("core::ptr::drop_in_place"), None);
  assert_eq!(file_of(""), None);
}
