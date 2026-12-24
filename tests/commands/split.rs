//! Plans a run, runs its parts and merges them.

use std::fs;

use crate::support::Project;
use serde_json::Value;

const PLAN: [&str; 6] =
  ["plan", "--target-time", "0s", "--max-jobs", "3", "--locked"];

fn run_part(project: &Project, number: usize) -> bool {
  let number = number.to_string();
  let part = ["run", "--plan", "dissect-plan", "--chunk", &number];
  project.dissect(&part).status.success()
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
  assert!((1..=3).all(|number| run_part(&project, number)));
  project.succeed(&["merge"]);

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
fn a_plan_without_affected_tests_has_no_parts() {
  let project = Project::recorded();
  let text = project.succeed(&PLAN);
  assert!(text.starts_with("No change affects a test."), "{text}");
  project.succeed(&["merge"]);
}
