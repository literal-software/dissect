use super::super::Cause;
use super::super::support::{BEFORE, Project, record, tests, trace};
use super::*;
use crate::project::Environment;

fn selected(record: &Record, project: &Project, names: &[&str]) -> Vec<String> {
  let selection = Selection::between(record, project.snapshot(), &tests(names));
  selection
    .selected()
    .into_iter()
    .map(|test| test.name)
    .collect()
}

#[test]
fn an_unchanged_project_runs_only_the_failed_test() {
  let project = Project::new(&BEFORE);
  let record = record(&project);

  assert_eq!(selected(&record, &project, &["one", "two", "red"]), ["red"]);
}

#[test]
fn a_changed_function_selects_the_tests_that_ran_it() {
  let record = record(&Project::new(&BEFORE));
  let edited = Project::new(&[("f", "1"), ("g", "2")]);

  assert_eq!(selected(&record, &edited, &["one", "two"]), ["two"]);
}

#[test]
fn a_removed_function_selects_the_tests_that_ran_it() {
  let record = record(&Project::new(&BEFORE));
  let edited = Project::new(&[("f", "1")]);
  let selection =
    Selection::between(&record, edited.snapshot(), &tests(&["two"]));

  let reasons = &selection.decisions[0].reasons;
  assert!(matches!(reasons[..], [Reason::Function(_, Cause::Removed)]));
}

#[test]
fn a_new_test_is_selected() {
  let project = Project::new(&BEFORE);
  let record = record(&project);

  assert_eq!(selected(&record, &project, &["one", "three"]), ["three"]);
}

#[test]
fn an_empty_record_selects_each_test_as_new() {
  let mut project = Project::new(&BEFORE);
  project.environment = Environment::with_compiler("newer");

  let selection = Selection::between(
    &Record::default(),
    project.snapshot(),
    &tests(&["one"]),
  );

  assert_eq!(selection.decisions[0].reasons, [Reason::New]);
}

#[test]
fn a_run_moves_only_the_entries_of_its_tests() {
  let mut record = record(&Project::new(&BEFORE));
  let edited = Project::new(&[("f", "1"), ("g", "2")]);
  let all = tests(&["one", "two"]);

  let traces = vec![trace("two", true, &["f", "g"])];
  record.update(edited.snapshot(), &all, traces);

  assert!(selected(&record, &edited, &["one", "two"]).is_empty());
  let undone = Project::new(&BEFORE);
  assert_eq!(selected(&record, &undone, &["one", "two"]), ["two"]);
}

#[test]
fn a_trace_with_an_unknown_function_does_not_count() {
  let project = Project::new(&BEFORE);
  let mut record = Record::default();
  let traces = vec![trace("one", true, &["f", "unknown"])];
  record.update(project.snapshot(), &tests(&["one"]), traces);

  assert_eq!(selected(&record, &project, &["one"]), ["one"]);
}
