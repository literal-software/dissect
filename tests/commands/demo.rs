//! Compares the selection with a full run on the demo application.
//!
//! A tool that skips tests must never skip one that fails.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::support::Project;

/// Each change in `demo/changes`, with the number of tests that it selects.
const CHANGES: [(&str, usize); 10] = [
  ("01-comment", 0),
  ("02-one-function", 5),
  ("03-constant", 19),
  ("04-renamed-field", 7),
  ("05-data-file", 10),
  ("06-template", 4),
  ("07-new-test", 1),
  ("08-broken-rounding", 57),
  ("09-tax-rate", 40),
  ("10-manifest", 294),
];

#[test]
fn each_change_selects_every_test_that_it_breaks() {
  let project = Project::demo();
  project.succeed(&["run"]);

  for (change, expected) in CHANGES {
    apply(&project, change, &[]);
    let selected = project.selected();
    let failing = project.failing();
    apply(&project, change, &["--reverse"]);

    assert!(failing.is_subset(&selected), "{change}: {failing:?}");
    assert_eq!(selected.len(), expected, "{change}: {selected:?}");
  }
}

/// Puts one bug after another into the code. This takes minutes, so CI runs
/// it once a week.
#[test]
#[ignore = "slow"]
fn each_bug_selects_every_test_that_it_breaks() {
  let project = Project::demo();
  project.succeed(&["run"]);
  let mut caught = 0;

  for bug in bugs(&project.path("crates")) {
    fs::write(&bug.path, &bug.after).unwrap();

    // Some bugs do not compile, and they say nothing about the selection.
    if project.dissect(&["status"]).status.success() {
      let selected = project.selected();
      let failing = project.failing();
      let missed: Vec<_> = failing.difference(&selected).collect();
      assert!(missed.is_empty(), "{}: {missed:?}", bug.name);
      caught += usize::from(!failing.is_empty());
    }

    fs::write(&bug.path, &bug.before).unwrap();
  }

  println!("{caught} bugs broke a test, and each such test was selected");
  assert!(caught > 50);
}

fn apply(project: &Project, change: &str, options: &[&str]) {
  let status = Command::new("git")
    .args(["apply", "--unsafe-paths"])
    .args(options)
    .arg(format!("changes/{change}.patch"))
    .current_dir(project.path(""))
    .env("GIT_CEILING_DIRECTORIES", project.path(".."))
    .status()
    .unwrap();
  assert!(status.success(), "{change} does not apply");
}

/// A source file with one change that is probably wrong.
struct Bug {
  name: String,
  path: std::path::PathBuf,
  before: String,
  after: String,
}

/// The texts that a bug replaces.
const SWAPS: [(&str, &str); 14] = [
  (" + ", " - "),
  (" - ", " + "),
  (" * ", " + "),
  (" / ", " * "),
  (" % ", " / "),
  (" < ", " <= "),
  (" > ", " >= "),
  (" >= ", " > "),
  (" == ", " != "),
  (" && ", " || "),
  ("true", "false"),
  ("0,", "1,"),
  ("1)", "2)"),
  ("\"", "\"x"),
];

/// One bug for each place where a swap fits, over all source files.
fn bugs(folder: &Path) -> Vec<Bug> {
  let mut bugs = Vec::new();

  for krate in fs::read_dir(folder).unwrap() {
    for file in fs::read_dir(krate.unwrap().path().join("src")).unwrap() {
      let path = file.unwrap().path();
      let before = fs::read_to_string(&path).unwrap();
      bugs.extend(bugs_in(&path, &before));
    }
  }

  bugs
}

fn bugs_in(path: &Path, before: &str) -> Vec<Bug> {
  let mut bugs = Vec::new();

  for (old, new) in SWAPS {
    for (at, _) in before.match_indices(old) {
      let after =
        format!("{}{new}{}", &before[..at], &before[at + old.len()..]);
      let line = before[..at].lines().count();
      let name = format!("{}:{line} `{old}` to `{new}`", path.display());
      let (path, before) = (path.to_owned(), before.to_owned());
      bugs.push(Bug {
        name,
        path,
        before,
        after,
      });
    }
  }

  bugs
}
