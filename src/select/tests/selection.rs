use std::collections::HashSet;

use super::super::Cause;
use super::*;
use crate::fingerprint::{Definition, Digest, Index, Role, Summary};
use crate::project::{Dependencies, Environment, Files, Named, Settings};
use crate::record::Trace;

/// A project with counted functions, each given as a name and its code.
struct Project {
  index: Index,
  environment: Environment,
  files: Files,
  sources: HashSet<String>,
  named: Named,
  settings: Settings,
}

impl Project {
  fn new(functions: &[(&str, &str)]) -> Self {
    let definitions = functions
      .iter()
      .map(|(name, code)| Definition {
        symbol: (*name).to_owned(),
        digest: Digest::of(code),
        references: Vec::new(),
        role: Role::Counted,
        source: None,
      })
      .collect();
    let summary = Summary {
      definitions,
      unit: String::new(),
      sources: Vec::new(),
      millis: 0,
    };

    Self {
      index: Index::new(vec![summary], &Dependencies::default()),
      environment: Environment::default(),
      files: Files::default(),
      sources: HashSet::new(),
      named: Named::default(),
      settings: Settings::default(),
    }
  }

  fn snapshot(&self) -> Snapshot<'_> {
    Snapshot {
      environment: &self.environment,
      index: &self.index,
      compile_millis: 0,
      files: &self.files,
      dependencies: Digest::of(""),
      compiled: &self.sources,
      sources: &self.sources,
      named: &self.named,
      settings: &self.settings,
    }
  }
}

fn tests(names: &[&str]) -> BTreeSet<TestId> {
  names.iter().map(|name| TestId::new("app", name)).collect()
}

fn trace(test: &str, passed: bool, functions: &[&str]) -> Trace {
  use crate::fingerprint::reference_of;

  Trace {
    test: TestId::new("app", test),
    passed,
    millis: 5,
    functions: functions.iter().map(|it| reference_of(it)).collect(),
  }
}

/// `one` ran `f`, `two` ran `f` and `g`, and `red` failed.
fn record(project: &Project) -> Record {
  let mut record = Record::default();
  let traces = vec![
    trace("one", true, &["f"]),
    trace("two", true, &["f", "g"]),
    trace("red", false, &["f"]),
  ];

  record.update(project.snapshot(), &tests(&["one", "two", "red"]), traces);
  record
}

fn selected(record: &Record, project: &Project, names: &[&str]) -> Vec<String> {
  let selection = Selection::between(record, project.snapshot(), &tests(names));
  selection
    .selected()
    .into_iter()
    .map(|test| test.name)
    .collect()
}

const BEFORE: [(&str, &str); 2] = [("f", "1"), ("g", "1")];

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
  let project = Project::new(&BEFORE);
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
