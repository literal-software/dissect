//! Follows a project over several runs.

use std::fs;

use crate::support::{Project, names};

const CART: &str = "shop/src/cart.rs";

#[test]
fn a_broken_test_stays_selected_until_it_passes() {
  let project = Project::recorded();
  project.edit(CART, "price).sum()", "price).sum::<u32>() + 1");

  assert!(!project.dissect(&["run"]).status.success());
  assert_eq!(project.selected(), names(&["cart total"]));

  project.edit(CART, "price).sum::<u32>() + 1", "price).sum()");
  project.succeed(&["run"]);
  assert!(project.selected().is_empty());
}

#[test]
fn a_run_without_recording_selects_the_same_tests_again() {
  let project = Project::recorded();
  project.edit(CART, "price).sum()", "price).sum::<u32>()");
  project.edit(CART, "found = *value", "found = *value; drop(1)");
  let before = project.selected();

  project.succeed(&["run", "--no-record"]);
  assert_eq!(project.selected(), before);
  assert!(!before.is_empty());
}

#[test]
fn an_unchanged_project_needs_no_build() {
  let project = Project::recorded();
  let text = project.succeed(&["run"]);
  assert_eq!(text, "Nothing changed. 18 tests up to date\n");
}

#[test]
fn a_record_file_in_the_project_is_no_file_of_the_project() {
  let project = Project::new();
  let run = ["run", "--record-file", "record"];
  project.succeed(&run);
  assert!(project.succeed(&run).starts_with("Nothing changed."));
}

#[test]
fn an_explanation_names_the_changed_function() {
  let project = Project::recorded();
  project.edit(CART, "price).sum()", "price).sum::<u32>() + 1");

  let changed = project.succeed(&["explain", "cart total"]);
  assert!(
    changed.contains("shop::cart::Cart>::total changed"),
    "{changed}"
  );

  let same = project.succeed(&["explain", "greets"]);
  assert!(same.contains("skipped: it ran"), "{same}");
}

#[test]
fn an_unknown_test_name_is_an_error() {
  let output = Project::recorded().dissect(&["explain", "nothing"]);
  let errors = String::from_utf8(output.stderr).unwrap();

  assert!(!output.status.success());
  assert_eq!(
    errors.lines().last(),
    Some("error: no test has the name `nothing`")
  );
}

#[test]
fn cargo_test_runs_the_programs_with_affected_tests() {
  let project = Project::new();
  let run = ["run", "--runner", "cargo-test"];
  project.succeed(&run);
  assert!(project.succeed(&run).starts_with("Nothing changed."));

  project.edit(CART, "found = *value", "found = *value; drop(1)");
  let text = project.succeed(&run);
  assert!(text.contains("no change affects shop::receipt"), "{text}");
  assert!(text.contains("test largest_number ... ok"), "{text}");
}

#[test]
fn an_ignored_test_that_the_profile_leaves_out_does_not_count() {
  let project = Project::new();
  let tests = "shop/tests/shipping.rs";
  project.edit(tests, "#[test]", "#[test]\n#[ignore]");

  fs::create_dir(project.path(".config")).unwrap();
  fs::write(
    project.path(".config/nextest.toml"),
    "[profile.default]\ndefault-filter = 'not test(=post)'\n",
  )
  .unwrap();

  let run = ["run", "--include-ignored"];
  project.succeed(&run);
  assert!(project.succeed(&run).starts_with("Nothing changed."));
}
