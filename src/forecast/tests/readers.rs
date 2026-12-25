use std::collections::HashSet;
use std::rc::Rc;

use super::*;
use crate::fingerprint::Digest;
use crate::project::{Files, Named, Settings};
use crate::record::{Entry, Passed};

/// The configuration of Cargo counts for each test that can read it.
const CONFIGURATION: &str = ".cargo/config.toml";

fn entry(files: &[&str]) -> Entry {
  let files = files.iter().map(|it| ((*it).to_owned(), Digest::of(it)));
  let passed = Passed {
    functions: Vec::new(),
    files: Rc::new(files.collect()),
    startup: Digest::of(""),
  };

  Entry {
    millis: 1,
    passed: Some(passed),
  }
}

/// The names of the tests that can read the file.
fn readers_of(path: &str) -> Vec<String> {
  let mut record = Record::default();
  let all = entry(&[CONFIGURATION, "notes.txt"]);
  record.insert(TestId::new("shop", "reads"), all);
  record.insert(TestId::new("shop", "limited"), entry(&["notes.txt"]));
  record.insert(TestId::new("shop", "failed"), Entry::failed(1));

  let (files, settings) = (Files::default(), Settings::default());
  let (sources, named) = (HashSet::new(), Named::default());
  let readable = Readable::new(&files, &settings, &sources, &named);
  let found = readers(&record, &readable, &[], path);
  found.into_iter().map(|test| test.name.clone()).collect()
}

#[test]
fn only_tests_with_the_file_in_their_entry_count() {
  assert_eq!(readers_of(CONFIGURATION), ["reads"]);
}

#[test]
fn a_file_that_no_code_names_has_no_readers() {
  assert!(readers_of("notes.txt").is_empty());
}
