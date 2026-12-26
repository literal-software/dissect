use super::*;
use crate::coverage::sample;

#[test]
fn the_functions_stand_below_their_file_with_their_lines() {
  let found = Untested {
    functions: vec![
      sample("app::cart::add", Some(("src/cart.rs", 7))),
      sample("app::cart::total", Some(("src/cart.rs", 112))),
      sample("app::main", Some(("src/main.rs", 3))),
    ],
    total: 1_200,
    recorded_tests: 9,
    ..Untested::default()
  };

  assert_eq!(
    untested(&found),
    "\
src/cart.rs
    7  app::cart::add
  112  app::cart::total

src/main.rs
  3  app::main

3 of 1,200 functions ran in no recorded test
"
  );
}

#[test]
fn a_build_without_line_tables_shows_only_the_paths() {
  let found = Untested {
    functions: vec![sample("app::a", None), sample("app::b", None)],
    total: 2,
    ..Untested::default()
  };

  let text = "app::a\napp::b\n\n2 of 2 functions ran in no recorded test\n";
  assert_eq!(untested(&found), text);
}

#[test]
fn the_facts_about_the_tests_come_last() {
  let found = Untested {
    total: 5,
    older: 2,
    ignored: 1,
    failed_tests: 1,
    new_tests: 3,
    ..Untested::default()
  };

  assert_eq!(
    untested(&found),
    "\
0 of 5 functions ran in no recorded test
  counted as run, but changed since then: 2 functions
  not listed, because of `// dissect: ignore`: 1 function
  failed last time, so not in the record: 1 test
  no result yet, so not in the record: 3 tests
"
  );
}

#[test]
fn a_project_without_a_record_gets_one_line() {
  let text = "No test has a record. `cargo dissect run` makes one\n";
  assert_eq!(untested(&Untested::default()), text);
}

#[test]
fn a_limit_without_a_function_says_so() {
  let found = Untested {
    recorded_tests: 1,
    ..Untested::default()
  };
  assert_eq!(untested(&found), "No function matches\n");
}
