//! Asks the record which tests ran a function or can read a file.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::Value;

use crate::support::Project;

const TOTAL: &str = "<shop::cart::Cart>::total";
const PRICES: &str = "shop/data/prices.txt";

#[test]
fn a_function_lists_only_the_tests_that_ran_it() {
  let project = Project::recorded();

  let text = project.succeed(&["tests", TOTAL]);
  assert!(
    text.starts_with(&format!("{TOTAL}\n  shop::cart total\n")),
    "{text}"
  );
  assert!(text.ends_with(", 1 test\n"), "{text}");

  let text = project.succeed(&["tests", "shop::receipt::heading"]);
  assert!(text.contains("  shop::receipt heading\n"), "{text}");
  assert!(
    text.contains("  shop::receipt heading_in_a_process\n"),
    "{text}"
  );
  assert!(!text.contains("footer"), "{text}");
}

#[test]
fn a_file_lists_only_the_tests_that_can_read_it() {
  let project = Project::recorded();
  let expected = format!("{PRICES}\n  shop::files prices\n1 file, 1 test\n");

  assert_eq!(project.succeed(&["tests", PRICES]), expected);

  let path = format!("./{PRICES}");
  assert_eq!(project.succeed(&["tests", &path]), expected);
}

#[test]
fn a_name_without_a_match_is_no_error() {
  let project = Project::recorded();

  assert_eq!(
    project.succeed(&["tests", "nothing_like_this"]),
    "No recorded function or file matches `nothing_like_this`\n"
  );
  assert_eq!(
    project.succeed(&["tests", "shop/src/cart.rs"]),
    "shop/src/cart.rs is compiled. Give the name of a function in it\n"
  );
}

#[test]
fn a_project_without_a_record_names_the_command_that_makes_one() {
  let project = Project::new();
  let expected = "No record exists yet. `cargo dissect run` makes one\n";
  assert_eq!(project.succeed(&["tests", "total"]), expected);
  assert!(!project.path("target/dissect").exists());
}

#[test]
fn the_json_has_the_same_tests_as_the_text() {
  let project = Project::recorded();
  let text = project.succeed(&["tests", "shop::cart"]);
  let json = project.succeed(&["tests", "shop::cart", "--json"]);
  let json: Value = serde_json::from_str(&json).unwrap();

  assert!(json["total"].as_u64() >= Some(18), "{json}");
  assert_eq!(json["failed"], 0);
  assert_eq!(json["files"].as_array().unwrap().len(), 0);

  let mut lines = String::new();

  for function in json["functions"].as_array().unwrap() {
    lines += &format!("{}\n", function["name"].as_str().unwrap());

    for test in function["tests"].as_array().unwrap() {
      let program = test["program"].as_str().unwrap();
      let name = test["name"].as_str().unwrap();
      lines += &format!("  {program} {name}\n");
    }
  }

  assert!(lines.contains(TOTAL), "{lines}");
  assert!(text.starts_with(&lines), "{text}\n{lines}");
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
  let before = files(&project.path("target/dissect"));

  // This code does not compile.
  project.edit("shop/src/cart.rs", "price).sum()", "price).sum(");
  let text = project.succeed(&["tests", TOTAL]);

  assert!(text.contains("  shop::cart total\n"), "{text}");
  assert_eq!(files(&project.path("target/dissect")), before);
}

/// Every file in the folder with the time of its last change.
fn files(folder: &Path) -> BTreeMap<PathBuf, SystemTime> {
  let mut found = BTreeMap::new();

  for entry in fs::read_dir(folder).unwrap() {
    let path = entry.unwrap().path();

    if path.is_dir() {
      found.extend(files(&path));
    } else {
      let time = fs::symlink_metadata(&path).unwrap().modified().unwrap();
      found.insert(path, time);
    }
  }

  found
}
