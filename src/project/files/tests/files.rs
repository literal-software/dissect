use std::path::Path;

use super::*;
use crate::project::{FileRule, Patterns};

fn patterns(texts: &[&str]) -> Patterns {
  Patterns::new(texts.iter().map(ToString::to_string).collect()).unwrap()
}

fn files(paths: &[&str]) -> Files {
  let digests = paths.iter().map(|it| ((*it).to_owned(), Digest::of(it)));
  Files(digests.collect())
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
fn a_rule_wins_over_the_ignored_files() {
  let settings = with_rule(&["docs/**"], &["app docs"]);

  assert!(!is_ignored(&settings, "docs/guide.md"));
  assert!(is_ignored(&settings, "README.md"));
}

#[test]
fn a_watched_file_is_not_ignored() {
  let settings = Settings {
    watch: patterns(&["docs/*.md"]),
    ..Settings::default()
  };

  assert!(!is_ignored(&settings, "docs/guide.md"));
  assert!(is_ignored(&settings, "README.md"));
}

#[test]
fn an_ignored_file_is_relevant_when_it_is_compiled() {
  let all = files(&["README.md", "docs/guide.md", "src/lib.rs"]);
  let compiled = HashSet::from(["README.md".to_owned()]);
  let relevant = all.relevant(&Settings::default(), &compiled);

  let paths: Vec<_> = relevant.0.into_keys().collect();
  assert_eq!(paths, ["README.md", "src/lib.rs"]);
}

#[test]
fn changes_lists_added_edited_and_deleted_files() {
  let before = files(&["deleted", "edited", "same"]);
  let mut after = files(&["added", "edited", "same"]);
  after.0.insert("edited".to_owned(), Digest::of("new"));

  assert_eq!(before.changes(&after), ["added", "deleted", "edited"]);
}

#[test]
fn a_relative_path_has_no_steps_back() {
  let path = |text| relative(Path::new("/work"), Path::new(text));

  assert_eq!(path("/work/src/../data/a.txt"), "data/a.txt");
  assert_eq!(path("./src/lib.rs"), "src/lib.rs");
  assert_eq!(path("../other/a.rs"), "../other/a.rs");
}
