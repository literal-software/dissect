use super::super::support::{BEFORE, Project, record, tests, trace};
use super::*;
use crate::project::Environment;

const ALL: [&str; 4] = ["one", "two", "three", "red"];

/// The tests that run after both records are joined.
fn selected(record: Record, other: Record, project: &Project) -> Vec<String> {
  let all = tests(&ALL);
  let record = combine(record, other, project.snapshot(), &all);
  let selection = Selection::between(&record, project.snapshot(), &all);
  selection.selected().into_iter().map(|it| it.name).collect()
}

/// A record in which `one` ran `f`, `two` ran `g`, and `three` ran both.
fn passed(project: &Project) -> Record {
  let mut record = Record::default();
  let traces = vec![
    trace("one", true, &["f"]),
    trace("two", true, &["g"]),
    trace("three", true, &["f", "g"]),
    trace("red", true, &["f"]),
  ];
  record.update(project.snapshot(), &tests(&ALL), traces);
  record
}

#[test]
fn a_test_runs_only_when_no_record_matches() {
  // One branch changed `f`, and the other one changed `g`.
  let ours = Project::new(&[("f", "2"), ("g", "1")]);
  let theirs = Project::new(&[("f", "1"), ("g", "2")]);
  let both = Project::new(&[("f", "2"), ("g", "2")]);

  let selected = selected(passed(&ours), passed(&theirs), &both);
  assert_eq!(selected, ["three"]);
}

#[test]
fn an_older_match_of_the_other_record_counts_only_with_its_code() {
  let before = Project::new(&BEFORE);
  let after = Project::new(&[("f", "3"), ("g", "1")]);

  let selected = selected(passed(&before), passed(&before), &after);
  assert_eq!(selected, ["one", "red", "three"]);
}

#[test]
fn a_failed_test_runs_although_it_passed_on_the_other_branch() {
  let project = Project::new(&BEFORE);
  let selected = selected(record(&project), passed(&project), &project);
  assert_eq!(selected, ["red"]);
}

#[test]
fn a_test_that_only_the_other_record_has_does_not_run() {
  let project = Project::new(&BEFORE);
  let mut ours = passed(&project);
  let known = tests(&["one", "two", "red"]);
  ours.update(project.snapshot(), &known, Vec::new());

  assert!(selected(ours, passed(&project), &project).is_empty());
}

#[test]
fn a_record_of_another_compiler_does_not_count() {
  let mut newer = Project::new(&BEFORE);
  newer.environment = Environment::with_compiler("newer");
  let older = Project::new(&BEFORE);

  // The record that fits the build wins, on either side.
  assert!(selected(passed(&older), passed(&newer), &newer).is_empty());
  assert!(selected(passed(&newer), passed(&older), &newer).is_empty());
  assert_eq!(selected(passed(&older), passed(&older), &newer).len(), 4);
}

#[test]
fn a_joined_record_survives_a_round_trip() {
  let folder = tempfile::tempdir().unwrap();
  let path = folder.path().join("record");
  let ours = passed(&Project::new(&[("f", "2"), ("g", "1")]));
  let theirs = passed(&Project::new(&[("f", "1"), ("g", "2")]));
  let both = Project::new(&[("f", "2"), ("g", "2")]);
  let all = tests(&ALL);

  let joined = combine(ours, theirs, both.snapshot(), &all);
  joined.write(&path).unwrap();
  let read = Record::read(&path).unwrap();
  assert_eq!(selected(read, Record::default(), &both), ["three"]);
}
