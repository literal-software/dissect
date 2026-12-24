//! Plans a run, runs its parts and merges them.

use std::collections::BTreeSet;
use std::fs;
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
  assert_eq!(plan["selected"], 18);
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
  assert_eq!(text, "Nothing changed. 18 tests up to date\n");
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
