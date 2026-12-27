//! Asks the record which tests ran a function or can read a file.

use serde_json::Value;

use crate::support::Project;

const TOTAL: &str = "<shop::cart::Cart>::total";
const PRICES: &str = "shop/data/prices.txt";

/// A function lists only the tests that ran it.
fn check_functions(project: &Project) {
  let text = project.succeed(&["tests", TOTAL]);
  assert!(
    text.starts_with(&format!("{TOTAL}\n  shop::cart total\n")),
    "function: {text}"
  );
  assert!(text.ends_with(", 1 test\n"), "function: {text}");

  let text = project.succeed(&["tests", "shop::receipt::heading"]);
  assert!(
    text.contains("  shop::receipt heading\n"),
    "function: {text}"
  );
  assert!(
    text.contains("  shop::receipt heading_in_a_process\n"),
    "function: {text}"
  );
  assert!(!text.contains("footer"), "function: {text}");
}

/// A file lists only the tests that can read it.
fn check_files(project: &Project) {
  let expected = format!("{PRICES}\n  shop::files prices\n1 file, 1 test\n");

  assert_eq!(project.succeed(&["tests", PRICES]), expected, "file: path");

  let path = format!("./{PRICES}");
  assert_eq!(
    project.succeed(&["tests", &path]),
    expected,
    "file: path with a dot"
  );
}

/// A name without a match is no error.
fn check_no_match(project: &Project) {
  assert_eq!(
    project.succeed(&["tests", "nothing_like_this"]),
    "No recorded function or file matches `nothing_like_this`\n",
    "no match: unknown name"
  );
  assert_eq!(
    project.succeed(&["tests", "shop/src/cart.rs"]),
    "shop/src/cart.rs is compiled. Give the name of a function in it\n",
    "no match: compiled file"
  );
}

#[test]
fn a_project_without_a_record_names_the_command_that_makes_one() {
  let project = Project::new();
  let expected = "No record exists yet. `cargo dissect run` makes one\n";
  assert_eq!(project.succeed(&["tests", "total"]), expected);
  assert!(!project.path("target/dissect").exists());
}

/// The JSON has the same tests as the text.
fn check_json(project: &Project) {
  let text = project.succeed(&["tests", "shop::cart"]);
  let json = project.succeed(&["tests", "shop::cart", "--json"]);
  let json: Value = serde_json::from_str(&json).unwrap();

  assert!(json["total"].as_u64() >= Some(18), "json: {json}");
  assert_eq!(json["failed"], 0, "json: failed tests");
  assert_eq!(json["files"].as_array().unwrap().len(), 0, "json: files");

  let mut lines = String::new();

  for function in json["functions"].as_array().unwrap() {
    lines += &format!("{}\n", function["name"].as_str().unwrap());

    for test in function["tests"].as_array().unwrap() {
      let program = test["program"].as_str().unwrap();
      let name = test["name"].as_str().unwrap();
      lines += &format!("  {program} {name}\n");
    }
  }

  assert!(lines.contains(TOTAL), "json: {lines}");
  assert!(text.starts_with(&lines), "json: {text}\n{lines}");
}

#[test]
fn a_lookup_has_the_tests_of_the_record() {
  let project = Project::recorded();

  check_functions(&project);
  check_files(&project);
  check_no_match(&project);
  check_json(&project);
}

#[test]
fn a_failed_test_is_counted_apart() {
  let project = Project::recorded();
  let source = "shop/src/cart.rs";
  project.edit(source, "price).sum()", "price).sum::<u32>() + 1");
  assert!(!project.dissect(&["run"]).status.success());

  let text = project.succeed(&["tests", TOTAL]);
  assert!(!text.contains("shop::cart total"), "{text}");

  let last = "1 test has no record, because it failed\n";
  assert!(text.ends_with(last), "{text}");
}

#[test]
fn a_lookup_builds_nothing() {
  let project = Project::recorded();
  let before = project.built_files();

  // This code does not compile.
  project.edit("shop/src/cart.rs", "price).sum()", "price).sum(");
  let text = project.succeed(&["tests", TOTAL]);

  assert!(text.contains("  shop::cart total\n"), "{text}");
  assert_eq!(project.built_files(), before);
}
