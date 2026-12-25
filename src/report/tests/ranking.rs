use std::rc::Rc;

use serde_json::json;

use super::*;
use crate::fingerprint::Digest;
use crate::record::{Entry, Passed, Version};

const PRICE: (&str, &str) = ("shop::cart::price", "");
const TOTAL: (&str, &str) = ("shop::cart::total", "");
const COUNT: (&str, &str) = ("shop::stock::count", "");

/// Adds a test that ran a version of each function: its path and its code.
fn add(
  record: &mut Record,
  test: TestId,
  millis: u32,
  functions: &[(&str, &str)],
) {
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
    millis,
    passed: Some(passed),
  };

  record.insert(test, entry);
}

/// The order of the names is neither the order of the times nor of the
/// numbers of tests.
fn record() -> Record {
  let mut record = Record::default();
  let old_total = (TOTAL.0, "old");
  let test = |name| TestId::new("shop", name);
  add(&mut record, test("add"), 40, &[PRICE, TOTAL]);
  add(&mut record, test("list"), 2_300, &[COUNT]);
  add(&mut record, test("sum"), 700, &[old_total, COUNT]);
  add(&mut record, test("zero"), 700, &[TOTAL]);
  record
}

#[test]
fn the_slowest_test_and_the_most_used_function_are_first() {
  let expected = "\
Slowest tests
   2.3 s  shop list
  700 ms  shop sum
  700 ms  shop zero
   40 ms  shop add
Functions that the most tests ran
  3 tests  1.4 s  shop::cart::total
  2 tests  3.0 s  shop::stock::count
   1 test  40 ms  shop::cart::price
4 tests, 3.7 s in total
";
  assert_eq!(Ranking::new(&record()).text(10), expected);
}

#[test]
fn the_text_counts_what_it_leaves_out() {
  let expected = "\
Slowest tests
   2.3 s  shop list
  700 ms  shop sum
  and 2 more tests
Functions that the most tests ran
  3 tests  1.4 s  shop::cart::total
  2 tests  3.0 s  shop::stock::count
  and 1 more function
4 tests, 3.7 s in total
";
  assert_eq!(Ranking::new(&record()).text(2), expected);
}

#[test]
fn equal_numbers_of_tests_have_the_order_of_their_time() {
  let mut record = Record::default();
  add(&mut record, TestId::new("shop", "a"), 1, &[PRICE]);
  add(&mut record, TestId::new("shop", "b"), 2, &[COUNT, TOTAL]);

  let ranking = Ranking::new(&record);
  let names: Vec<_> = ranking.functions.iter().map(|it| it.name).collect();
  assert_eq!(names, [TOTAL.0, COUNT.0, PRICE.0]);
}

#[test]
fn a_test_counts_once_for_functions_with_the_same_path() {
  let mut record = Record::default();
  let versions = [(TOTAL.0, "one"), (TOTAL.0, "two")];
  add(&mut record, TestId::new("shop", "sum"), 5, &versions);

  let ranking = Ranking::new(&record);
  assert_eq!(ranking.functions.len(), 1);
  assert_eq!(ranking.functions[0].tests, 1);
  assert_eq!(ranking.functions[0].millis, 5);
}

#[test]
fn a_failed_test_has_a_time_but_no_functions() {
  let mut record = record();
  record.insert(TestId::new("shop", "list"), Entry::failed(9_000));
  let text = Ranking::new(&record).text(1);
  let expected = "\
Slowest tests
  9.0 s  shop list (failed)
  and 3 more tests
Functions that the most tests ran
  3 tests  1.4 s  shop::cart::total
  and 2 more functions
4 tests, 10.4 s in total
1 test has no recorded functions, because it failed
";
  assert_eq!(text, expected);

  record.insert(TestId::new("shop", "sum"), Entry::failed(1));
  let last = "2 tests have no recorded functions, because they failed\n";
  assert!(Ranking::new(&record).text(1).ends_with(last));
}

#[test]
fn a_record_of_failed_tests_shows_no_functions() {
  let mut record = Record::default();
  record.insert(TestId::new("shop", "sum"), Entry::failed(3));

  let expected = "\
Slowest tests
  3 ms  shop sum (failed)
1 test, 3 ms in total
1 test has no recorded functions, because it failed
";
  assert_eq!(Ranking::new(&record).text(10), expected);
}

#[test]
fn the_entries_of_whole_programs_are_named_so() {
  let mut record = Record::default();
  add(&mut record, TestId::new("shop", "*"), 1_200, &[TOTAL]);
  add(&mut record, TestId::new("shop::api", "*"), 30, &[TOTAL]);

  let expected = "\
Slowest test programs
  1.2 s  shop *
  30 ms  shop::api *
Functions that the most test programs ran
  2 test programs  1.2 s  shop::cart::total
2 test programs, 1.2 s in total
";
  assert_eq!(Ranking::new(&record).text(10), expected);
}

#[test]
fn the_json_has_the_full_lists() {
  let mut record = Record::default();
  add(&mut record, TestId::new("shop", "sum"), 1_234, &[TOTAL]);
  record.insert(TestId::new("shop", "add"), Entry::failed(6));

  let expected = json!({
    "total": 2,
    "failed": 1,
    "millis": 1_240,
    "tests": [
      { "program": "shop", "name": "sum", "millis": 1_234, "passed": true },
      { "program": "shop", "name": "add", "millis": 6, "passed": false },
    ],
    "functions": [{ "name": TOTAL.0, "tests": 1, "millis": 1_234 }],
  });
  let found = serde_json::to_value(Ranking::new(&record)).unwrap();
  assert_eq!(found, expected);
}

#[test]
fn an_empty_record_names_the_command_that_fills_it() {
  assert_eq!(
    Ranking::new(&Record::default()).text(10),
    "No record exists yet. `cargo dissect run` makes one\n"
  );
}
