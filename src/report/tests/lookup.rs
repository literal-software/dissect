use std::rc::Rc;

use super::*;
use crate::fingerprint::Digest;
use crate::record::{Entry, Passed, Version};

/// Adds a version of each function and a test that ran them.
fn add(record: &mut Record, test: &str, functions: &[(&str, &str)]) {
  let versions = functions.iter().map(|(readable, code)| Version {
    name: format!("mangled {readable}"),
    readable: (*readable).to_owned(),
    own: Digest::of(code),
    digest: Digest::of(code),
  });
  let passed = Passed {
    functions: versions.map(|it| record.versions.insert(it)).collect(),
    files: Rc::default(),
    startup: Digest::of(""),
  };
  let entry = Entry {
    millis: 1,
    passed: Some(passed),
  };

  record.insert(TestId::new("shop", test), entry);
}

/// `sum` and `add` ran different versions of `shop::cart::total`.
fn record() -> Record {
  let mut record = Record::default();
  let (total, price) = ("shop::cart::total", "shop::cart::price");
  add(&mut record, "sum", &[(total, "old"), (price, "")]);
  add(&mut record, "add", &[(total, "new")]);
  add(&mut record, "other", &[("shop::stock::count", "")]);
  record
}

fn text(record: &Record, query: &str) -> String {
  Lookup::new(record, query, query, None).text()
}

#[test]
fn the_versions_of_a_function_are_one_group() {
  let expected = "\
shop::cart::total
  shop add
  shop sum
1 function, 2 tests
";
  assert_eq!(text(&record(), "total"), expected);
}

#[test]
fn a_test_of_several_functions_counts_once() {
  let expected = "\
shop::cart::price
  shop sum
shop::cart::total
  shop add
  shop sum
2 functions, 2 tests
";
  assert_eq!(text(&record(), "shop::cart"), expected);
}

#[test]
fn a_file_has_its_readers() {
  let record = record();
  let test = TestId::new("shop", "sum");
  let of = |readers| Lookup::new(&record, "./a.txt", "a.txt", Some(readers));

  assert_eq!(
    of(BTreeSet::from([&test])).text(),
    "a.txt\n  shop sum\n1 file, 1 test\n"
  );
  assert_eq!(
    of(BTreeSet::new()).text(),
    "a.txt\n  no test\n1 file, 0 tests\n"
  );
}

#[test]
fn an_answer_without_a_match_counts_the_failed_tests_too() {
  let mut record = record();
  let none = "No recorded function or file matches `tax`\n";
  assert_eq!(text(&record, "tax"), none);

  record.insert(TestId::new("shop", "sum"), Entry::failed(1));
  let one = "1 test has no record, because it failed\n";
  assert_eq!(text(&record, "tax"), format!("{none}{one}"));

  record.insert(TestId::new("shop", "add"), Entry::failed(1));
  let two = "2 tests have no record, because they failed\n";
  assert_eq!(text(&record, "tax"), format!("{none}{two}"));
}

#[test]
fn a_compiled_file_asks_for_a_function() {
  let mut record = record();
  let path = "src/cart.rs";
  let files = [(path.to_owned(), Digest::of(""))];
  record.compiled = files.into_iter().collect();

  assert_eq!(
    text(&record, path),
    "src/cart.rs is compiled. Give the name of a function in it\n"
  );
}

#[test]
fn an_empty_record_names_the_command_that_fills_it() {
  assert_eq!(
    text(&Record::default(), "total"),
    "No record exists yet. `cargo dissect run` makes one\n"
  );
}
