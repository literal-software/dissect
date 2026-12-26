use super::*;

#[test]
fn the_arguments_of_a_function_are_removed() {
  let path = without_function_arguments("app::largest::<app::Map<u8, u16>>");
  assert_eq!(path, "app::largest");

  let closure = "app::each::<fn(u8) -> u16>::{closure#1}";
  assert_eq!(
    without_function_arguments(closure),
    "app::each::{closure#1}"
  );
}

#[test]
fn the_arguments_of_a_type_tell_two_impls_apart() {
  let path = "<app::List<u8> as core::convert::From<app::Set>>::from";

  assert_eq!(without_function_arguments(path), path);
  assert_eq!(
    without_arguments(path),
    "<app::List as core::convert::From>::from"
  );
}

#[test]
fn a_type_without_a_name_stays() {
  let path = "<[app::List<u8>] as app::Sum>::sum::<u8>";
  assert_eq!(without_arguments(path), "<[app::List] as app::Sum>::sum");
}

#[test]
fn a_closure_has_a_function_around_it() {
  let inner = "app::run::{closure#0}::{closure#12}";

  assert_eq!(around_closure(inner), Some("app::run::{closure#0}"));
  assert_eq!(around_closure("app::run"), None);
  assert_eq!(around_closure("app::run::<app::go::{closure#0}>"), None);
}

#[test]
fn a_method_of_a_trait_has_a_path_without_its_type() {
  let path = "<app::List<u8> as app::Sum<u8>>::sum::{closure#0}";

  assert_eq!(of_trait(path), "app::Sum::sum::{closure#0}");
  assert_eq!(of_trait("<app::Cart>::total"), "<app::Cart>::total");
}

#[test]
fn a_name_in_the_source_includes_its_closures() {
  let path = "<app::Cart>::total::{closure#0}::{closure#1}";

  assert_eq!(name_in_source(path), "total::{closure#0}::{closure#1}");
  assert_eq!(name_in_source("app::run"), "run");
  assert_eq!(name_in_source("run"), "run");
}
