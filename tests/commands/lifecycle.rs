//! Follows a project over several runs.

use std::fs;

use crate::support::{Project, names};

const CART: &str = "shop/src/cart.rs";
const CARGO_TEST: [&str; 2] = ["--runner", "cargo-test"];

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
fn a_damaged_record_selects_every_test() {
  let project = Project::new();
  let every = project.selected();
  project.succeed(&["run"]);
  assert!(project.selected().is_empty());

  let record = project.path("target/dissect/default/record");
  assert!(record.exists());
  fs::write(&record, [255; 20]).unwrap();

  let output = project.dissect(&["status"]);
  let errors = String::from_utf8(output.stderr).unwrap();
  assert!(output.status.success(), "{errors}");
  assert!(errors.contains("warning: "), "{errors}");
  assert!(errors.contains("record is damaged."), "{errors}");
  assert_eq!(project.selected(), every);

  project.succeed(&["run"]);
  assert!(project.succeed(&["run"]).starts_with("Nothing changed."));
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
  assert_eq!(text, "Nothing changed. 19 tests up to date\n");
}

#[test]
fn a_record_file_in_the_project_is_no_file_of_the_project() {
  let project = Project::new();
  let run = ["run", "--record-file", "record"];
  project.succeed(&run);
  assert!(project.succeed(&run).starts_with("Nothing changed."));
}

#[test]
fn other_build_options_with_the_same_record_need_a_build() {
  let project = Project::new();
  let feature = "[features]\nsurcharge = []\n\n[dependencies]";
  let sum = "price).sum::<u32>() + u32::from(cfg!(feature = \"surcharge\"))";
  project.edit("shop/Cargo.toml", "[dependencies]", feature);
  project.edit(CART, "price).sum()", sum);

  let run = ["run", "--record-file", "record"];
  project.succeed(&run);

  // The feature changes the total, so the test of the total fails.
  let text =
    project.crash(&[&run[..], &["--features", "shop/surcharge"]].concat());
  assert!(text.contains("cart total"), "{text}");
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
fn a_cargo_test_run_that_lists_the_tests_records_nothing() {
  let project = Project::new();
  let all = project.selected_by(&CARGO_TEST);
  assert!(!all.is_empty());

  for command in ["run", "record"] {
    let list = [&[command], &CARGO_TEST[..], &["--", "--list"]].concat();
    let output = project.dissect(&list);
    let errors = String::from_utf8(output.stderr).unwrap();

    assert!(output.status.success(), "{errors}");
    assert_eq!(project.selected_by(&CARGO_TEST), all);
    assert!(errors.contains("The record stays the same."), "{errors}");
  }
}

#[test]
fn a_filtered_cargo_test_run_keeps_a_broken_program_selected() {
  let project = Project::new();
  let run = [&["run"], &CARGO_TEST[..]].concat();
  project.succeed(&run);

  project.edit(CART, "price).sum()", "price).sum::<u32>() + 1");
  let affected = project.selected_by(&CARGO_TEST);
  assert!(!affected.is_empty());

  project.succeed(&[&run[..], &["--", "no_such_test"]].concat());
  assert_eq!(project.selected_by(&CARGO_TEST), affected);
  assert!(!project.dissect(&run).status.success());
}

#[test]
fn a_cargo_test_run_with_one_thread_is_recorded() {
  let project = Project::new();
  let run = [&["run"], &CARGO_TEST[..], &["--", "--test-threads", "1"]];
  project.succeed(&run.concat());
  assert!(project.selected_by(&CARGO_TEST).is_empty());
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

#[test]
fn cargo_test_runs_a_program_again_for_its_ignored_tests() {
  let project = Project::new();
  project.edit("shop/tests/shipping.rs", "#[test]", "#[test]\n#[ignore]");

  let run = ["run", "--runner", "cargo-test"];
  let text = project.succeed(&run);
  assert!(text.contains("test post ... ignored"), "{text}");

  let with_ignored = ["run", "--runner", "cargo-test", "--include-ignored"];
  let text = project.succeed(&with_ignored);
  assert!(text.contains("test post ... ok"), "{text}");
  assert!(
    project
      .succeed(&with_ignored)
      .starts_with("Nothing changed.")
  );

  // The results without the ignored tests are still in the record.
  let status = ["status", "--runner", "cargo-test"];
  let text = project.succeed(&status);
  assert!(text.contains("No change affects a test"), "{text}");
}

#[test]
fn a_backtrace_names_the_functions_only_on_request() {
  let project = Project::recorded();
  project.edit(CART, "price).sum()", "price).sum::<u32>() + too_much()");
  let path = project.path(CART);
  let broken = "\nfn too_much() -> u32 {\n  panic!(\"no money\")\n}\n";
  let source = fs::read_to_string(&path).unwrap() + broken;
  fs::write(path, source).unwrap();

  let report = project.crash(&["run"]);
  assert!(report.contains("no money"), "{report}");
  assert!(!report.contains("too_much"), "{report}");

  // Another build of the same code selects only the test that failed.
  let named = ["--function-names"];
  assert_eq!(project.selected_by(&named), names(&["cart total"]));

  let report = project.crash(&["run", "--function-names"]);
  assert!(report.contains("too_much"), "{report}");
  assert_eq!(project.selected(), names(&["cart total"]));
}
