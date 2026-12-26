use super::*;
use crate::fingerprint::{
  Definition, Digest, Role, SourceLine, Summary, reference_of,
};
use crate::project::{Dependencies, Environment, Files, Named, Settings};
use crate::record::{Snapshot, TestId, Trace};

/// A counted function: its path, its code and its line in `src/lib.rs`.
type Sample<'a> = (&'a str, &'a str, Option<u32>);

fn index(functions: &[Sample<'_>]) -> Index {
  index_with(functions, &[])
}

/// The second list has the functions without code.
fn index_with(functions: &[Sample<'_>], uncalled: &[Sample<'_>]) -> Index {
  let counted = functions.iter().map(|it| (it, Role::Counted));
  let uncalled = uncalled.iter().map(|it| (it, Role::Uncalled));
  let definitions: Vec<_> = counted
    .chain(uncalled)
    .map(|((path, code, line), role)| Definition {
      symbol: (*path).to_owned(),
      digest: Digest::of(code),
      references: Vec::new(),
      role,
      source: line.map(|line| SourceLine {
        file: "src/lib.rs".to_owned(),
        line,
      }),
    })
    .collect();
  let summary = Summary::of(&definitions);
  Index::new(vec![summary], &Dependencies::default())
}

fn tests(names: &[&str]) -> Tests {
  let all: std::collections::BTreeSet<_> =
    names.iter().map(|name| TestId::new("app", name)).collect();
  Tests {
    active: all.clone(),
    all,
  }
}

/// The record of a run. Each test has the functions that it ran. One without
/// functions failed.
fn record(index: &Index, runs: &[(&str, &[&str])]) -> Record {
  let traces = runs.iter().map(|(test, functions)| Trace {
    test: TestId::new("app", test),
    passed: !functions.is_empty(),
    millis: 1,
    functions: functions.iter().map(|it| reference_of(it)).collect(),
  });
  let names: Vec<_> = runs.iter().map(|it| it.0).collect();
  let sources = HashSet::new();
  let snapshot = Snapshot {
    environment: &Environment::default(),
    index,
    compile_millis: 0,
    files: &Files::default(),
    dependencies: Digest::of(""),
    compiled: &sources,
    sources: &sources,
    named: &Named::default(),
    settings: &Settings::default(),
  };

  let mut record = Record::default();
  record.update(snapshot, &tests(&names).all, traces.collect());
  record
}

fn find(
  record: &Record,
  index: &Index,
  names: &[&str],
  limit: Option<&str>,
) -> Untested {
  let inputs = Inputs {
    record,
    index,
    tests: &tests(names),
    test_code: &TestCode::default(),
    target_folder: "target",
    macro_crates: &HashSet::from(["labels".to_owned()]),
  };
  Untested::find(inputs, limit)
}

fn paths(untested: &Untested) -> Vec<&str> {
  let functions = untested.functions.iter();
  functions.map(|it| it.path.as_str()).collect()
}

#[test]
fn a_function_that_no_test_ran_is_untested() {
  let index = index(&[("app::b", "", Some(2)), ("app::a", "", Some(9))]);
  let record = record(&index, &[("one", &["app::b"])]);
  let found = find(&record, &index, &["one"], None);

  assert_eq!(paths(&found), ["app::a"]);
  assert_eq!((found.total, found.recorded_tests), (2, 1));
}

#[test]
fn a_function_that_changed_since_a_test_ran_it_counts_as_run() {
  let before = index(&[("app::a", "1", None)]);
  let after = index(&[("app::a", "2", None)]);
  let record = record(&before, &[("one", &["app::a"])]);
  let found = find(&record, &after, &["one"], None);

  assert!(found.functions.is_empty());
  assert_eq!((found.total, found.older), (1, 1));
}

#[test]
fn a_test_that_is_gone_ran_nothing() {
  let index = index(&[("app::a", "", None)]);
  let record = record(&index, &[("one", &["app::a"])]);

  assert_eq!(paths(&find(&record, &index, &["two"], None)), ["app::a"]);
}

#[test]
fn the_tests_without_recorded_functions_are_counted() {
  let index = index(&[("app::a", "", None)]);
  let record = record(&index, &[("one", &["app::a"]), ("red", &[])]);
  let found = find(&record, &index, &["one", "red", "new"], None);

  assert_eq!((found.failed_tests, found.new_tests), (1, 1));
}

#[test]
fn the_instances_of_a_generic_function_count_once() {
  let index = index(&[
    ("app::max::<u8>", "", Some(1)),
    ("app::max::<u16>", "", Some(1)),
    ("<app::List<u8>>::add", "", Some(5)),
    ("<app::List<u16>>::add", "", Some(5)),
    ("<app::Id as core::From<u8>>::from", "", Some(7)),
    ("<app::Id as core::From<u16>>::from", "", Some(9)),
  ]);
  let ran = ["app::max::<u8>", "<app::Id as core::From<u8>>::from"];
  let record = record(&index, &[("one", &ran)]);
  let found = find(&record, &index, &["one"], None);

  let expected = ["<app::List>::add", "<app::Id as core::From<u16>>::from"];
  assert_eq!(paths(&found), expected);
  assert_eq!(found.total, 4);
}

#[test]
fn a_default_method_counts_once_for_all_types() {
  let index = index(&[
    ("<app::Post as app::Carrier>::days", "", Some(3)),
    ("<app::Courier as app::Carrier>::days", "", Some(3)),
    ("<app::Post as app::Carrier>::price", "", Some(9)),
    ("<app::Courier as app::Carrier>::price", "", Some(12)),
  ]);
  let record = record(&index, &[("one", &[])]);
  let found = find(&record, &index, &["one"], None);

  let expected = [
    "app::Carrier::days",
    "<app::Post as app::Carrier>::price",
    "<app::Courier as app::Carrier>::price",
  ];
  assert_eq!(paths(&found), expected);
}

#[test]
fn a_closure_belongs_to_its_function_until_that_ran() {
  let index = index(&[
    ("app::ran", "", Some(1)),
    ("app::ran::{closure#0}", "", Some(2)),
    ("app::ran::{closure#0}::{closure#0}", "", Some(2)),
    ("app::not::<u8>", "", Some(5)),
    ("app::not::<u8>::{closure#0}", "", Some(6)),
    ("app::LAZY::{closure#0}", "", Some(9)),
  ]);
  let record = record(&index, &[("one", &["app::ran"])]);
  let found = find(&record, &index, &["one"], None);

  let expected = [
    "app::ran::{closure#0}",
    "app::not",
    "app::LAZY::{closure#0}",
  ];
  assert_eq!(paths(&found), expected);
  assert_eq!(found.total, 4);
}

#[test]
fn an_ignored_function_is_only_counted() {
  let mut index = index(&[
    ("app::log", "", Some(1)),
    ("app::a", "", Some(5)),
    ("app::b", "", Some(9)),
  ]);
  index.ignore(|source| source.line < 9);
  let record = record(&index, &[("one", &["app::a"])]);
  let found = find(&record, &index, &["one"], None);

  assert_eq!(paths(&found), ["app::b"]);
  assert_eq!((found.total, found.ignored), (2, 1));
}

#[test]
fn a_limit_is_a_part_of_the_path_or_of_the_file() {
  let index = index(&[("app::add", "", Some(1)), ("app::total", "", None)]);
  let record = record(&index, &[("one", &[])]);
  let limited = |text| find(&record, &index, &["one"], Some(text));

  assert_eq!(paths(&limited("total")), ["app::total"]);
  assert_eq!(paths(&limited("src/")), ["app::add"]);
  assert_eq!(limited("total").total, 1);
  assert_eq!(limited("nothing").total, 0);
}

#[test]
fn a_function_that_nothing_calls_is_untested() {
  let index = index_with(
    &[("app::a", "", Some(1))],
    &[
      ("app::unused", "", Some(5)),
      ("app::unused::{closure#0}", "", Some(6)),
    ],
  );
  let record = record(&index, &[("one", &["app::a"])]);

  let found = find(&record, &index, &["one"], None);
  assert_eq!(paths(&found), ["app::unused"]);
}

#[test]
fn a_library_without_the_code_of_a_generic_function_does_not_hide_it() {
  let uncalled = [
    ("app::max::<_>", "", Some(1)),
    ("<app::List<_>>::add", "", Some(5)),
  ];

  // A build without line tables still has the lines of the coverage map.
  for lines in [[Some(1), Some(5), Some(9)], [None; 3]] {
    let compiled = [
      ("app::max::<u8>", "", lines[0]),
      ("<app::List<u8>>::add", "", lines[1]),
      ("<app::Cart as app::Sum>::sum", "", lines[2]),
    ];
    let index = index_with(&compiled, &uncalled);
    let ran = compiled.map(|it| it.0);
    let record = record(&index, &[("one", &ran)]);

    let found = find(&record, &index, &["one"], None);
    assert_eq!((found.functions.len(), found.total), (0, 3));
  }
}

#[test]
fn a_macro_that_only_the_compiler_runs_does_not_count() {
  let uncalled = [("labels::heading", "", Some(1))];
  let index = index_with(&[("labels::parse", "", Some(9))], &uncalled);
  let record = record(&index, &[("one", &[])]);

  let found = find(&record, &index, &["one"], None);
  assert_eq!(paths(&found), ["labels::parse"]);
}
