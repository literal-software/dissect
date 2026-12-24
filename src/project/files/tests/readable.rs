use super::*;
use crate::fingerprint::Digest;
use crate::project::{FileRule, Patterns};

fn patterns(texts: &[&str]) -> Patterns {
  Patterns::new(texts.iter().map(ToString::to_string).collect()).unwrap()
}

fn files(paths: &[&str]) -> Files {
  let digests = paths.iter().map(|it| ((*it).to_owned(), Digest::of(it)));
  digests.collect()
}

fn read_by(test: &str, settings: &Settings) -> Vec<String> {
  let paths = ["data/users.json", "notes.txt", "src/lib.rs"];
  let files = files(&paths);
  let compiled = HashSet::from(["src/lib.rs".to_owned()]);
  let named = Named::default();
  let readable = Readable::new(&files, settings, &compiled, &named);
  let is_read = |path: &str| {
    let none = Files::default();
    readable.by(test).only(|it| it == path).changes(&none) == [path]
  };

  let read = paths.into_iter().filter(|path| is_read(path));
  read.map(str::to_owned).collect()
}

fn with_rule(paths: &[&str], tests: &[&str]) -> Settings {
  let rule = FileRule {
    paths: patterns(paths),
    tests: patterns(tests),
  };
  Settings {
    files: vec![rule],
    ..Settings::default()
  }
}

#[test]
fn an_unknown_file_belongs_to_every_test() {
  let read = read_by("app first", &Settings::default());
  assert_eq!(read, ["data/users.json", "notes.txt"]);
}

#[test]
fn a_rule_limits_a_file_to_its_tests() {
  let settings = with_rule(&["data/**"], &["app users*"]);

  assert_eq!(read_by("app first", &settings), ["notes.txt"]);
  assert_eq!(
    read_by("app users_load", &settings),
    ["data/users.json", "notes.txt"]
  );
}

#[test]
fn a_rule_can_name_a_source_file_that_a_test_reads() {
  let settings = with_rule(&["src/**"], &["app style"]);
  assert!(read_by("app style", &settings).contains(&"src/lib.rs".into()));
}

#[test]
fn tests_with_the_same_rules_share_a_set() {
  let settings = with_rule(&["data/**"], &["app users*"]);
  let (files, compiled) = (files(&["data/a.txt"]), HashSet::new());
  let named = Named::default();
  let readable = Readable::new(&files, &settings, &compiled, &named);

  assert!(Rc::ptr_eq(&readable.by("app one"), &readable.by("app two")));
  assert!(!Rc::ptr_eq(
    &readable.by("app one"),
    &readable.by("app users")
  ));
}

/// Whether a change of the file counts for a test when no code names it.
fn counts(path: &str, settings: &Settings) -> bool {
  let (files, named) = (Files::default(), Named::default());
  let sources = HashSet::from(["src/lib.rs".to_owned()]);
  let readable = Readable::new(&files, settings, &sources, &named);
  readable.counts(path, &TestId::new("app", "first"), &[])
}

#[test]
fn a_file_counts_when_a_setting_asks_for_it() {
  let watched = Settings {
    watch: patterns(&["*.txt"]),
    ..Settings::default()
  };

  assert!(!counts("notes.txt", &Settings::default()));
  assert!(counts("notes.txt", &watched));
  assert!(counts("notes.txt", &with_rule(&["*.txt"], &["app first"])));
}

#[test]
fn the_configuration_of_cargo_and_undeclared_source_count() {
  let settings = Settings::default();

  assert!(counts(".cargo/config.toml", &settings));
  assert!(!counts("app/config.toml", &settings));
  assert!(counts("tests/ui/error.rs", &settings));
  assert!(!counts("src/lib.rs", &settings));
}
