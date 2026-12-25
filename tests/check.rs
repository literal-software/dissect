//! Runs the scripts of `actions/check` with an imitation of GitHub's program.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use tempfile::TempDir;

const SCRIPT: &str =
  concat!(env!("CARGO_MANIFEST_DIR"), "/actions/check/check.sh");
const COUNT: &str =
  concat!(env!("CARGO_MANIFEST_DIR"), "/actions/check/count.sh");

/// Answers 1 for each artifact whose name is in the file `passed`, and fails
/// when there is no such file.
const GH: &str = r#"#!/usr/bin/env bash
name=${2##*name=}
[ -f "$PASSED" ] && grep -cx "$name" "$PASSED" || [ -f "$PASSED" ]
"#;

/// A repository with one source file and one document.
struct Repository {
  folder: TempDir,
}

impl Repository {
  fn new() -> Self {
    let folder = tempfile::tempdir().unwrap();
    let repository = Self { folder };
    repository.write("tools/gh", GH);
    let program = repository.folder.path().join("tools/gh");
    fs::set_permissions(program, fs::Permissions::from_mode(0o755)).unwrap();

    repository.git(&["init", "--quiet"]);
    repository.write("files/lib.rs", "fn one() {}");
    repository.write("files/docs/guide.md", "One");
    repository
  }

  fn write(&self, file: &str, text: &str) {
    let path = self.folder.path().join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
  }

  fn git(&self, arguments: &[&str]) {
    let mut command = Command::new("git");
    command.args(arguments).current_dir(self.folder.path());
    assert!(command.status().unwrap().success());
  }

  /// The key of the state and the shards that have to run.
  fn check(&self, event: &str) -> (String, String) {
    self.check_with(event, "default", "true")
  }

  fn check_with(
    &self,
    event: &str,
    name: &str,
    skip_tested: &str,
  ) -> (String, String) {
    self.git(&["add", "files"]);
    let tools = self.folder.path().join("tools");
    let path = std::env::var("PATH").unwrap();
    let path = format!("{}:{path}", tools.display());

    let output = Command::new(SCRIPT)
      .current_dir(self.folder.path())
      .env("PATH", path)
      .env("PASSED", self.folder.path().join("passed"))
      .env("SKIP_TESTED", skip_tested)
      .env("SHARDS", "3")
      .env("NAME", name)
      .env("IGNORE", "files/docs/**")
      .env("GITHUB_REPOSITORY", "owner/project")
      .env("GITHUB_EVENT_NAME", event)
      .output()
      .unwrap();
    assert!(output.status.success(), "{output:?}");

    let text = String::from_utf8(output.stdout).unwrap();
    let (key, shards) = text.trim_end().split_once('\n').unwrap();
    let key = key.strip_prefix("key=").unwrap();
    (
      key.to_owned(),
      shards.strip_prefix("shards=").unwrap().to_owned(),
    )
  }

  /// Notes that these shards passed.
  fn pass(&self, key: &str, shards: &[usize]) {
    let names = shards.iter();
    let names: Vec<_> = names
      .map(|shard| format!("dissect-passed-{key}-{shard}-of-3"))
      .collect();
    self.write("passed", &(names.join("\n") + "\n"));
  }
}

const ALL: &str = r#"["1/3","2/3","3/3"]"#;

#[test]
fn only_the_shards_that_did_not_pass_run() {
  if !Path::new(SCRIPT).exists() {
    return;
  }

  let repository = Repository::new();
  let (key, shards) = repository.check("pull_request");
  assert_eq!(shards, ALL, "GitHub gave no answer");

  repository.pass(&key, &[2]);
  assert_eq!(repository.check("pull_request").1, r#"["1/3","3/3"]"#);

  repository.pass(&key, &[1, 2, 3]);
  assert_eq!(repository.check("pull_request").1, "[]");
  assert_eq!(repository.check("push").1, ALL);
}

#[test]
fn a_changed_file_counts_unless_it_is_ignored() {
  if !Path::new(SCRIPT).exists() {
    return;
  }

  let repository = Repository::new();
  let (key, _) = repository.check("pull_request");
  repository.pass(&key, &[1, 2, 3]);

  repository.write("files/docs/guide.md", "Two");
  assert_eq!(repository.check("pull_request").1, "[]");

  repository.write("files/lib.rs", "fn two() {}");
  assert_eq!(repository.check("pull_request").1, ALL);
}

#[test]
fn every_shard_runs_when_the_check_is_off() {
  if !Path::new(SCRIPT).exists() {
    return;
  }

  let repository = Repository::new();
  let (key, _) = repository.check("pull_request");
  repository.pass(&key, &[1, 2, 3]);

  let (_, shards) = repository.check_with("pull_request", "default", "false");
  assert_eq!(shards, ALL);
}

#[test]
fn another_set_of_options_has_its_own_state() {
  if !Path::new(SCRIPT).exists() {
    return;
  }

  let repository = Repository::new();
  let (key, _) = repository.check("pull_request");
  repository.pass(&key, &[1, 2, 3]);

  let (_, shards) = repository.check_with("pull_request", "other", "true");
  assert_eq!(shards, ALL);
}

/// The number of shards for a package with three test programs, each with
/// `tests` tests.
fn count(tests: usize, shards: &str, max_shards: &str) -> String {
  let repository = Repository::new();
  let manifest = "[package]\nname = \"shop\"\nedition = \"2024\"\n";
  repository.write("files/Cargo.toml", manifest);
  repository.write("files/src/lib.rs", "");

  for program in ["one", "two", "three"] {
    let text = "#[test]\nfn a() {}\n".repeat(tests);
    repository.write(&format!("files/tests/{program}.rs"), &text);
  }

  repository.git(&["add", "files"]);
  let output = Command::new(COUNT)
    .current_dir(repository.folder.path().join("files"))
    .env("SHARDS", shards)
    .env("TESTS_PER_SHARD", "100")
    .env("MAX_SHARDS", max_shards)
    .output()
    .unwrap();
  assert!(output.status.success(), "{output:?}");

  String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

#[test]
fn the_number_of_tests_decides_the_number_of_shards() {
  if !Path::new(COUNT).exists() {
    return;
  }

  assert_eq!(count(0, "", "8"), "1");
  assert_eq!(count(33, "", "8"), "1");
  assert_eq!(count(34, "", "8"), "2");
  assert_eq!(count(500, "", "3"), "3", "the highest number");
  assert_eq!(count(500, "", "8"), "4", "a library and three programs");
  assert_eq!(count(500, "7", "8"), "7", "a fixed number");
}
