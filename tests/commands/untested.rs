//! Lists the functions that no recorded test ran.

use std::fs;

use serde_json::Value;

use crate::support::Project;

const CART: &str = "shop/src/cart.rs";
const TESTS: &str = "shop/tests/cart.rs";

const REFUND: &str = "
pub fn refund(paid: &[u32]) -> u32 {
  paid.iter().map(|price| price / 2).sum()
}
";

const UNCALLED: &str = "
#[allow(dead_code)]
fn hidden() {}

#[inline]
pub fn short() {}

pub fn generic<T>(_: T) {}
";

const REFUND_TEST: &str = "
#[test]
fn refund() {
  assert_eq!(shop::cart::refund(&[4]), 2);
}
";

fn append(project: &Project, file: &str, text: &str) {
  let path = project.path(file);
  let source = fs::read_to_string(&path).unwrap();
  fs::write(path, source + text).unwrap();
}

/// The paths of the untested functions.
fn untested(project: &Project) -> Vec<String> {
  let list = json(project, &[]);
  let functions = list["functions"].as_array().unwrap().iter();
  let paths = functions.map(|it| it["path"].as_str().unwrap().to_owned());
  paths.collect()
}

fn json(project: &Project, options: &[&str]) -> Value {
  let command = [&["untested", "--json"], options].concat();
  serde_json::from_str(&project.succeed(&command)).unwrap()
}

#[test]
fn a_function_is_listed_until_a_test_runs_it() {
  let project = Project::new();
  append(&project, CART, REFUND);
  project.succeed(&["run"]);
  assert_eq!(untested(&project), ["shop::cart::refund"]);

  append(&project, TESTS, REFUND_TEST);
  assert_eq!(untested(&project), ["shop::cart::refund"]);

  project.succeed(&["run"]);
  assert!(untested(&project).is_empty());
}

#[test]
fn a_function_without_code_is_listed() {
  let project = Project::new();
  append(&project, CART, UNCALLED);
  project.succeed(&["run"]);

  let expected = [
    "shop::cart::hidden",
    "shop::cart::short",
    "shop::cart::generic",
  ];
  assert_eq!(untested(&project), expected);

  append(
    &project,
    TESTS,
    "\n#[test]\nfn one() { shop::cart::generic(1); }\n",
  );
  project.succeed(&["run"]);
  assert_eq!(untested(&project), expected[..2]);
}

#[test]
fn the_text_and_the_json_agree() {
  let project = Project::new();
  append(&project, CART, REFUND);
  project.succeed(&["run"]);

  let list = json(&project, &[]);
  let total = list["total"].as_u64().unwrap();
  let refund = &list["functions"][0];
  assert_eq!(list["untested"], 1);
  assert!(list["recorded_tests"].as_u64() >= Some(18), "{list}");
  assert_eq!(refund["file"], CART);

  let source = fs::read_to_string(project.path(CART)).unwrap();
  let is_refund = |line: &str| line.starts_with("pub fn refund");
  let line = source.lines().position(is_refund).unwrap() + 1;
  assert_eq!(refund["line"], line);

  assert_eq!(
    project.succeed(&["untested"]),
    format!(
      "{CART}\n  {line}  shop::cart::refund\n\n\
       1 of {total} functions ran in no recorded test\n"
    )
  );
}

#[test]
fn a_text_limits_the_functions_to_a_path_or_a_file() {
  let project = Project::new();
  append(&project, CART, REFUND);
  project.succeed(&["run"]);

  let all = json(&project, &[])["total"].as_u64().unwrap();
  let cart = json(&project, &["src/cart.rs"]);
  assert_eq!(cart["untested"], 1);
  assert!(cart["total"].as_u64().unwrap() < all);

  assert_eq!(json(&project, &["shop::receipt"])["untested"], 0);
  assert_eq!(
    project.succeed(&["untested", "nothing"]),
    "No function matches\n"
  );
}

#[test]
fn a_failed_test_is_named_with_the_functions_that_it_alone_runs() {
  let project = Project::new();
  project.edit(CART, "price).sum()", "price).sum::<u32>() + 1");

  // Without the option, the runner stops at the first failure, and the
  // tests after it have no result.
  let run = project.dissect(&["run", "--", "--no-fail-fast"]);
  assert!(!run.status.success());

  let text = project.succeed(&["untested"]);
  assert!(text.contains("<shop::cart::Cart>::total\n"), "{text}");
  assert!(
    text.ends_with("  failed last time, so not in the record: 1 test\n"),
    "{text}"
  );
}

#[test]
fn a_changed_function_counts_as_run() {
  let project = Project::recorded();
  project.edit(CART, "found = *value", "found = *value; drop(1)");

  let text = project.succeed(&["untested"]);
  assert!(!text.contains("largest"), "{text}");
  assert!(
    text.ends_with("  counted as run, but changed since then: 1 function\n"),
    "{text}"
  );
}

#[test]
fn a_project_without_a_record_needs_no_build() {
  let project = Project::new();
  let text = "No test has a record. `cargo dissect run` makes one\n";

  assert_eq!(project.succeed(&["untested"]), text);
  assert_eq!(json(&project, &[])["recorded_tests"], 0);
  assert!(!project.path("target").exists());
}
