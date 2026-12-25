//! Plans a run, runs its parts and merges them.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

use crate::support::{Project, names};
use serde_json::Value;

const PLAN: [&str; 6] =
  ["plan", "--target-time", "0s", "--max-jobs", "3", "--locked"];

fn run_part(project: &Project, number: usize) -> bool {
  let number = number.to_string();
  let part = ["run", "--plan", "dissect-plan", "--chunk", &number];
  project.dissect(&part).status.success()
}

/// The names of the test programs in the archive of the plan.
fn packed_programs(project: &Project) -> BTreeSet<String> {
  let output = Command::new(env!("CARGO"))
    .args(["nextest", "list", "--list-type=binaries-only"])
    .args(["--message-format=json", "--archive-file"])
    .arg(project.path("dissect-plan/tests.tar.zst"))
    .current_dir(project.path("."))
    .output()
    .unwrap();

  let list: Value = serde_json::from_slice(&output.stdout).unwrap();
  let programs = list["rust-binaries"].as_object().unwrap();
  programs.keys().cloned().collect()
}

#[test]
fn the_parts_of_a_plan_make_one_record() {
  let project = Project::new();
  project.succeed(&["status"]);
  project.succeed(&[&PLAN[..], &["--workspace"]].concat());

  let plan = fs::read(project.path("dissect-plan/plan.json")).unwrap();
  let plan: Value = serde_json::from_slice(&plan).unwrap();
  assert_eq!(plan["selected"], 19);
  assert_eq!(plan["chunks"].as_array().unwrap().len(), 3);

  // The other machines have only the project and the plan.
  fs::remove_dir_all(project.path("target")).unwrap();
  fs::rename(project.path("Cargo.lock"), project.path("lock")).unwrap();
  assert!((1..=3).all(|number| run_part(&project, number)));
  project.succeed(&["merge"]);
  assert!(!project.path("Cargo.lock").exists());
  fs::rename(project.path("lock"), project.path("Cargo.lock")).unwrap();

  let text = project.succeed(&["run", "--workspace"]);
  assert!(text.starts_with("Nothing changed."), "{text}");
}

#[test]
fn a_missing_part_fails_the_merge_but_keeps_the_other_results() {
  let project = Project::new();
  project.succeed(&["status"]);
  project.succeed(&PLAN);
  assert!(run_part(&project, 1));

  assert!(!project.dissect(&["merge"]).status.success());
  assert_eq!(project.selected().len(), 12);
}

#[test]
fn a_plan_for_an_unchanged_project_builds_nothing() {
  let project = Project::new();
  let record = ["--record-file", "../record"];
  project.succeed(&[&["record"][..], &record].concat());
  fs::remove_dir_all(project.path("target")).unwrap();

  let text = project.succeed(&[&["plan"][..], &record].concat());
  assert!(!project.path("target").exists());
  assert_eq!(text, "Nothing changed. 19 tests up to date\n");
  assert!(!run_part(&project, 1));

  let merged = project.succeed(&["merge"]);
  assert_eq!(merged, text);
}

#[test]
fn a_plan_packs_only_the_programs_with_selected_tests() {
  let project = Project::recorded();
  project.succeed(&["plan", "--all"]);
  assert!(packed_programs(&project).len() > 1);

  project.edit("shop/src/shipping.rs", "9 + weight", "10 + weight - 1");
  project.succeed(&["plan"]);
  assert_eq!(packed_programs(&project), names(&["shop::shipping"]));
  assert!(run_part(&project, 1));
}

#[test]
fn a_plan_without_affected_tests_has_no_parts() {
  let project = Project::recorded();
  project.edit(
    "shop/src/shipping.rs",
    "pub struct Post;",
    "// A note.\npub struct Post;",
  );

  let text = project.succeed(&PLAN);
  assert!(text.starts_with("No change affects a test."), "{text}");
  project.succeed(&["merge"]);
}

/// The names of the crates that this command compiles.
fn compiled(project: &Project, arguments: &[&str]) -> BTreeSet<String> {
  let output = project.dissect(arguments);
  let errors = String::from_utf8(output.stderr).unwrap();
  assert!(output.status.success(), "{errors}");

  let lines = errors.lines().map(str::trim);
  lines
    .filter_map(|line| line.strip_prefix("Compiling "))
    .map(|line| line.split_whitespace().next().unwrap().to_owned())
    .collect()
}

#[test]
fn a_new_checkout_compiles_only_the_crates_that_changed() {
  let project = Project::recorded();
  let plan = ["plan", "--all", "--new-checkout"];

  // A checkout gives every file a new time.
  project.touch();
  assert_eq!(compiled(&project, &plan), names(&[]));

  project.edit("shop/src/shipping.rs", "9 + weight", "8 + weight");
  project.touch();
  assert_eq!(compiled(&project, &plan), names(&["shop"]));

  // Cargo gives the workspace crates other names when a dependency changes.
  project.edit("units/src/lib.rs", "(weight", "( weight");
  project.touch();
  let every = names(&["labels", "shop", "units"]);
  assert_eq!(compiled(&project, &plan), every);
}

#[test]
fn a_failed_build_leaves_nothing_to_reuse() {
  let project = Project::recorded();
  let plan = ["plan", "--all", "--new-checkout"];

  // The program compiles and the test does not.
  project.edit("shop/src/shipping.rs", "9 + weight", "8 + weight");
  project.edit("shop/tests/shipping.rs", "quote(&Courier, 1)", "missing");
  assert!(!project.dissect(&plan).status.success());

  project.edit("shop/src/shipping.rs", "8 + weight", "9 + weight");
  project.edit("shop/tests/shipping.rs", "missing", "quote(&Courier, 1)");
  project.touch();
  project.succeed(&plan);
  assert!(run_part(&project, 1));
}

/// How many builds of the dependency `units` a folder holds.
fn builds_of_units(folder: &Path) -> usize {
  let entries = fs::read_dir(folder).unwrap().map(|it| it.unwrap().path());

  entries
    .map(|path| {
      let name = path.file_name().unwrap().to_string_lossy();
      let is_library = name.starts_with("libunits") && name.ends_with(".rlib");

      if path.is_dir() {
        builds_of_units(&path)
      } else {
        usize::from(is_library)
      }
    })
    .sum()
}

#[test]
fn a_plan_deletes_the_dependencies_of_older_builds() {
  let project = Project::recorded();
  let target = project.path("target/dissect");
  assert_eq!(builds_of_units(&target), 1);

  project.edit("units/Cargo.toml", "0.1.0", "0.2.0");
  project.succeed(&["run"]);
  assert_eq!(builds_of_units(&target), 2);

  project.succeed(&["plan", "--all", "--new-checkout"]);
  assert_eq!(builds_of_units(&target), 1);
  assert!(run_part(&project, 1));
}
