use super::*;
use crate::fingerprint::{Definition, Role, Summary, reference_of};
use crate::project::{Dependencies, Named, Settings};

fn index() -> Index {
  let definition = |symbol: &str| Definition {
    symbol: symbol.to_owned(),
    digest: Digest::of(symbol),
    references: Vec::new(),
    role: Role::Counted,
    source: None,
  };
  let definitions = ["f", "g", "h"].map(definition).to_vec();
  let summary = Summary {
    definitions,
    unit: String::new(),
    sources: Vec::new(),
    millis: 0,
  };
  Index::new(vec![summary], &Dependencies::default())
}

fn trace(name: &str, functions: &[&str]) -> Trace {
  Trace {
    test: TestId::new("app", name),
    passed: true,
    millis: 7,
    functions: functions.iter().map(|it| reference_of(it)).collect(),
  }
}

fn updated(record: &mut Record, known: &[&str], traces: Vec<Trace>) {
  let known = known.iter().map(|name| TestId::new("app", name)).collect();
  let (index, sources) = (index(), HashSet::new());
  let (files, settings) = (Files::default(), Settings::default());
  let snapshot = Snapshot {
    environment: &Environment::default(),
    index: &index,
    compile_millis: 9,
    files: &files,
    dependencies: Digest::of(""),
    compiled: &sources,
    sources: &sources,
    named: &Named::default(),
    settings: &settings,
  };

  record.update(snapshot, &known, traces);
}

/// The names of the functions that a test ran.
fn functions(record: &Record, test: &str) -> Vec<String> {
  let entry = record.entry(&TestId::new("app", test)).unwrap();
  let passed = entry.passed.as_ref().unwrap();
  let names = passed.functions.iter().map(|it| record.versions.get(*it));
  names.map(|version| version.name.clone()).collect()
}

#[test]
fn a_record_survives_a_round_trip() {
  let folder = tempfile::tempdir().unwrap();
  let path = folder.path().join("record");
  let mut record = Record::default();
  let traces = vec![trace("one", &["h", "f"]), trace("two", &["g"])];
  updated(&mut record, &["one", "two"], traces);

  record.write(&path).unwrap();
  let read = Record::read(&path).unwrap();

  let mut names = functions(&read, "one");
  names.sort();
  assert_eq!(names, ["f", "h"]);
  assert_eq!(read.compile_millis, 9);
  assert_eq!(functions(&read, "two"), ["g"]);
}

#[test]
fn a_deleted_test_loses_its_entry_and_its_functions() {
  let folder = tempfile::tempdir().unwrap();
  let path = folder.path().join("record");
  let mut record = Record::default();
  let traces = vec![trace("one", &["f"]), trace("two", &["g"])];
  updated(&mut record, &["one", "two"], traces);
  updated(&mut record, &["one"], Vec::new());

  record.write(&path).unwrap();
  let read = Record::read(&path).unwrap();

  assert_eq!(read.len(), 1);
  assert_eq!(read.versions.all().len(), 1);
}

#[test]
fn a_missing_file_is_an_empty_record() {
  assert!(Record::read(Path::new("/no/such/file")).unwrap().is_empty());
}

#[test]
fn a_damaged_file_is_an_empty_record() {
  let folder = tempfile::tempdir().unwrap();
  let path = folder.path().join("record");

  for content in [&[255; 20][..], &[]] {
    std::fs::write(&path, content).unwrap();
    assert!(Record::read(&path).unwrap().is_empty());
  }
}

#[test]
fn a_truncated_file_is_an_empty_record() {
  let folder = tempfile::tempdir().unwrap();
  let path = folder.path().join("record");
  let mut record = Record::default();
  updated(&mut record, &["one"], vec![trace("one", &["f"])]);
  record.write(&path).unwrap();

  let whole = std::fs::read(&path).unwrap();
  std::fs::write(&path, &whole[..whole.len() / 2]).unwrap();
  assert!(Record::read(&path).unwrap().is_empty());
}

#[test]
fn a_path_that_cannot_be_read_is_an_error() {
  let folder = tempfile::tempdir().unwrap();
  assert!(Record::read(folder.path()).is_err());
}
