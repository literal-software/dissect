//! Uses the records of a pull request and of the main branch together.

use std::collections::BTreeSet;
use std::fs;

use serde_json::Value;

use crate::support::{Project, names};

/// A change of the cart that keeps its results, and one of the shipping.
const CART: [&str; 3] = [
  "shop/src/cart.rs",
  "price).sum()",
  "price).sum::<u32>() + 0",
];
const SHIPPING: [&str; 3] =
  ["shop/src/shipping.rs", "9 + weight", "8 + weight + 1"];

const BOTH: [&str; 4] = [
  "--record-file",
  "target/ours",
  "--other-record-file",
  "target/theirs",
];

fn apply(project: &Project, [file, before, after]: [&str; 3]) {
  project.edit(file, before, after);
}

fn undo(project: &Project, [file, before, after]: [&str; 3]) {
  project.edit(file, after, before);
}

/// The main branch has one change and the pull request the other one. The
/// project then has both changes.
fn two_branches(run: impl Fn(&Project, &str)) -> Project {
  let project = Project::new();
  apply(&project, CART);
  run(&project, "target/theirs");

  undo(&project, CART);
  apply(&project, SHIPPING);
  run(&project, "target/ours");

  apply(&project, CART);
  project
}

fn recorded() -> Project {
  two_branches(|project, file| {
    project.succeed(&["run", "--record-file", file]);
  })
}

#[test]
fn a_test_that_passed_on_one_branch_does_not_run() {
  let project = recorded();

  // Each record alone misses the change of the other branch.
  let ours = project.selected_by(&["--record-file", "target/ours"]);
  let theirs = project.selected_by(&["--record-file", "target/theirs"]);
  assert!(!ours.is_empty() && !theirs.is_empty());

  let selected = project.selected_by(&BOTH);
  let in_both: BTreeSet<_> = ours.intersection(&theirs).cloned().collect();
  assert_eq!(selected, in_both);

  // The new record of the pull request then has both changes.
  project.succeed(&[&["run"], &BOTH[..]].concat());
  assert!(
    project
      .selected_by(&["--record-file", "target/ours"])
      .is_empty()
  );
}

#[test]
fn a_change_after_both_runs_selects_its_tests() {
  let project = recorded();
  project.edit("shop/src/cart.rs", "sum::<u32>() + 0", "sum::<u32>() + 1");

  let alone = project.selected_by(&["--record-file", "target/theirs"]);
  let selected = project.selected_by(&BOTH);
  assert!(!selected.is_empty() && selected.is_subset(&alone));
  assert!(project.failing().is_subset(&selected));
}

#[test]
fn a_branch_without_a_record_takes_the_other_one() {
  let project = Project::new();
  project.succeed(&["run", "--record-file", "theirs"]);

  // These files are in the workspace, but they are no files of the project.
  let both = ["--record-file", "ours", "--other-record-file", "theirs"];
  let text = project.succeed(&[&["run"], &both[..]].concat());
  assert!(text.starts_with("Nothing changed."), "{text}");
  assert!(project.selected_by(&["--record-file", "ours"]).is_empty());
}

#[test]
fn a_test_that_failed_runs_again_on_the_state_of_the_main_branch() {
  let project = Project::new();
  project.succeed(&["run", "--record-file", "target/theirs"]);

  project.edit("shop/src/shipping.rs", "9 + weight", "8 + weight");
  let ours = ["--record-file", "target/ours"];
  let run = [&["run"], &ours[..], &["--", "--no-fail-fast"]].concat();
  assert!(!project.dissect(&run).status.success());
  let failed = project.selected_by(&ours);

  // Every test passed on these files, but not in the last run.
  project.edit("shop/src/shipping.rs", "8 + weight", "9 + weight");
  assert!(!failed.is_empty());
  assert_eq!(project.selected_by(&BOTH), failed);

  let text = project.succeed(&[&["run"], &BOTH[..]].concat());
  assert!(!text.starts_with("Nothing changed."), "{text}");
}

#[test]
fn a_shard_that_passed_on_the_main_branch_starts_no_machine() {
  let options = ["--workspace", "--records"];
  let project = two_branches(|project, folder| {
    for shard in ["1/3", "2/3", "3/3"] {
      let run = ["run", "--shard", shard];
      project.succeed(&[&run, &options[..], &[folder]].concat());
    }
  });

  let machines = |more: &[&str]| {
    let arguments = ["machines", "--max-machines", "3", "--out", "out.json"];
    project
      .succeed(&[&arguments, &options[..], &["target/ours"], more].concat());
    let text = fs::read_to_string(project.path("out.json")).unwrap();
    fs::remove_file(project.path("out.json")).unwrap();
    let result: Value = serde_json::from_str(&text).unwrap();
    let count = result["machines"].as_array().unwrap().len();
    (count, result["tests"].as_u64().unwrap())
  };

  let (_, alone) = machines(&[]);
  let (_, joined) = machines(&["--other-records", "target/theirs"]);
  assert!(joined < alone, "{joined} and {alone}");

  // The pull request gets the state of the main branch.
  undo(&project, SHIPPING);
  assert_eq!(machines(&["--other-records", "target/theirs"]), (0, 0));

  // Its own record then shows that too.
  assert_eq!(machines(&[]), (0, 0));
}

#[test]
fn a_plan_carries_the_joined_record() {
  let project = recorded();
  project.succeed(&[&["plan"], &BOTH[..]].concat());

  let plan = fs::read_to_string(project.path("dissect-plan/plan.json"));
  let plan: Value = serde_json::from_str(&plan.unwrap()).unwrap();
  let chunks = plan["chunks"].as_array().unwrap().len();

  for number in 1..=chunks {
    let number = number.to_string();
    let part = ["run", "--plan", "dissect-plan", "--chunk", &number];
    project.succeed(&part);
  }

  // The job that merges the parts has no record of its own.
  project.succeed(&["merge", "--record-file", "target/merged"]);
  assert_eq!(
    project.selected_by(&["--record-file", "target/merged"]),
    names(&[])
  );

  // A plan without a build carries the record too.
  let record = [
    "--record-file",
    "target/none",
    "--other-record-file",
    "target/merged",
  ];
  let text = project.succeed(&[&["plan"], &record[..]].concat());
  assert!(text.starts_with("Nothing changed."), "{text}");
  project.succeed(&["merge", "--record-file", "target/again"]);
  assert_eq!(
    project.selected_by(&["--record-file", "target/again"]),
    names(&[])
  );
}

/// Each pair of a harmless change and one that breaks tests, on two branches.
#[test]
fn no_failing_test_is_missed_after_two_changes() {
  let project = Project::demo();

  for (theirs, ours) in [
    ("02-one-function", "08-broken-rounding"),
    ("09-tax-rate", "04-renamed-field"),
  ] {
    let record = |change: &str, file: &str| {
      project.apply(change, &[]);
      project.dissect(&["run", "--record-file", file, "--", "--no-fail-fast"]);
    };

    record(theirs, "target/theirs");
    project.apply(theirs, &["--reverse"]);
    record(ours, "target/ours");
    project.apply(theirs, &[]);

    let selected = project.selected_by(&BOTH);
    let alone = project.selected_by(&["--record-file", "target/ours"]);
    let failing = project.failing();
    assert!(!failing.is_empty());
    assert!(failing.is_subset(&selected), "{theirs} and {ours}");
    assert!(selected.is_subset(&alone), "{theirs} and {ours}");

    project.apply(theirs, &["--reverse"]);
    project.apply(ours, &["--reverse"]);
  }
}
