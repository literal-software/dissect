//! A copy of the sample project that a test can change.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, SystemTime};

use serde_json::Value;
use tempfile::TempDir;

/// A project in a temporary folder.
pub struct Project {
  folder: TempDir,
}

impl Project {
  /// Copies the sample with one example of each kind of code.
  pub fn new() -> Self {
    Self::copy_of("tests/fixtures/shop")
  }

  /// Copies the demo application.
  pub fn demo() -> Self {
    Self::copy_of("demo")
  }

  fn copy_of(source: &str) -> Self {
    let folder = tempfile::tempdir().unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(source);
    copy(&source, folder.path());
    Self { folder }
  }

  /// Copies the project and records every test.
  pub fn recorded() -> Self {
    let project = Self::new();
    project.succeed(&["run"]);
    project
  }

  /// The path of a file in the project.
  pub fn path(&self, file: &str) -> PathBuf {
    self.folder.path().join(file)
  }

  /// Replaces a text that must be in the file.
  pub fn edit(&self, file: &str, before: &str, after: &str) {
    let path = self.path(file);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains(before), "`{before}` is not in {file}");
    fs::write(path, text.replace(before, after)).unwrap();
  }

  /// Applies a change from `demo/changes`.
  pub fn apply(&self, change: &str, options: &[&str]) {
    let status = Command::new("git")
      .args(["apply", "--unsafe-paths"])
      .args(options)
      .arg(format!("changes/{change}.patch"))
      .current_dir(self.path(""))
      .env("GIT_CEILING_DIRECTORIES", self.path(".."))
      .status()
      .unwrap();
    assert!(status.success(), "{change} does not apply");
  }

  /// Gives every file a new time, as a checkout does.
  pub fn touch(&self) {
    let time = SystemTime::now() + Duration::from_secs(2);
    touch(self.folder.path(), time);
  }

  /// Every file of the build with the time of its last change.
  pub fn built_files(&self) -> BTreeMap<PathBuf, SystemTime> {
    files(&self.path("target/dissect"))
  }

  /// Runs `cargo dissect` with these arguments.
  pub fn dissect(&self, arguments: &[&str]) -> Output {
    self.command(arguments).output().unwrap()
  }

  fn command(&self, arguments: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cargo-dissect"));
    command
      .arg("dissect")
      .args(arguments)
      .current_dir(self.folder.path())
      .env_remove("CARGO_TARGET_DIR")
      .env("CARGO_TERM_COLOR", "never");
    command
  }

  /// Runs a command that must succeed, and gives what it prints.
  pub fn succeed(&self, arguments: &[&str]) -> String {
    let output = self.dissect(arguments);
    let text = String::from_utf8(output.stdout).unwrap();
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{arguments:?}\n{text}\n{errors}");
    text
  }

  /// Runs tests that must fail, and gives the report with its backtraces.
  pub fn crash(&self, arguments: &[&str]) -> String {
    let output = self
      .command(arguments)
      .env("RUST_BACKTRACE", "1")
      .output()
      .unwrap();
    assert!(!output.status.success(), "{arguments:?}");

    let text = [output.stdout, output.stderr].concat();
    String::from_utf8(text).unwrap()
  }

  /// The tests that a run would select, such as `cart total`.
  pub fn selected(&self) -> BTreeSet<String> {
    self.selected_by(&[])
  }

  /// Runs every test and gives those that fail. The normal record keeps its
  /// content.
  pub fn failing(&self) -> BTreeSet<String> {
    let file = "target/full-record";
    let _ = fs::remove_file(self.path(file));
    let options = ["--record-file", file];

    let run = [&["record"], &options[..], &["--", "--no-fail-fast"]].concat();
    let passed = self.dissect(&run).status.success();

    let failing = self.selected_by(&options);
    assert_eq!(passed, failing.is_empty());
    failing
  }

  /// The tests that a run with these options would select.
  pub fn selected_by(&self, options: &[&str]) -> BTreeSet<String> {
    let text = self.succeed(&[&["status", "--json"], options].concat());
    let status: Value = serde_json::from_str(&text).unwrap();
    let tests = status["tests"].as_array().unwrap();

    tests
      .iter()
      .filter(|test| test["selected"] == true)
      .map(|test| {
        let program = test["program"].as_str().unwrap();
        let program = program.trim_start_matches("shop::");
        format!("{program} {}", test["name"].as_str().unwrap())
      })
      .collect()
  }
}

/// The names as a set, to compare them with a selection.
pub fn names(names: &[&str]) -> BTreeSet<String> {
  names.iter().map(|name| (*name).to_owned()).collect()
}

fn touch(folder: &Path, time: SystemTime) {
  for entry in fs::read_dir(folder).unwrap() {
    let path = entry.unwrap().path();

    if path.ends_with("target") || path.ends_with("dissect-plan") {
      continue;
    }

    if path.is_dir() {
      touch(&path, time);
    } else {
      let file = fs::File::options().write(true).open(path).unwrap();
      file.set_modified(time).unwrap();
    }
  }
}

fn copy(from: &Path, to: &Path) {
  fs::create_dir_all(to).unwrap();

  for entry in fs::read_dir(from).unwrap() {
    let entry = entry.unwrap();

    if entry.file_name() == "target" {
      continue;
    }

    let target = to.join(entry.file_name());

    if entry.file_type().unwrap().is_dir() {
      copy(&entry.path(), &target);
    } else {
      fs::copy(entry.path(), target).unwrap();
    }
  }
}

/// Every file in the folder with the time of its last change.
fn files(folder: &Path) -> BTreeMap<PathBuf, SystemTime> {
  let mut found = BTreeMap::new();

  for entry in fs::read_dir(folder).unwrap() {
    let path = entry.unwrap().path();

    if path.is_dir() {
      found.extend(files(&path));
    } else {
      let time = fs::symlink_metadata(&path).unwrap().modified().unwrap();
      found.insert(path, time);
    }
  }

  found
}
