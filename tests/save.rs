//! Runs the script of `actions/save` with an imitation of GitHub's program.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

const SCRIPT: &str = concat!(
  env!("CARGO_MANIFEST_DIR"),
  "/actions/save/delete-replaced.sh"
);

/// Answers from two files, and writes down what the script deletes.
const GH: &str = r#"#!/usr/bin/env bash
here=$(dirname "$0")
if [ "$2" = --silent ]; then
  [ ! -e "$here/refuse" ] && echo "${5#repos/o/r/actions/}" >> "$here/deleted"
elif [[ $2 == *caches\?key=records-* ]]; then
  jq -r "$4" "$here/caches.json"
elif [[ $2 == *caches* ]]; then
  jq -r "$4" <<< '{"actions_caches": []}'
else
  jq -r "$4" "$here/artifacts.json"
fi
"#;

const CACHES: &str = r#"{"actions_caches": [
  {"id": 1, "created_at": "2026-01-01"},
  {"id": 3, "created_at": "2026-01-03"},
  {"id": 2, "created_at": "2026-01-02"}
]}"#;

/// One artifact as GitHub describes it.
fn artifact(id: u32, name: &str, branch: &str, head: u32) -> String {
  format!(
    r#"{{"id": {id}, "name": "{name}", "expired": false,
      "created_at": "2026-01-0{id}",
      "workflow_run": {{"head_branch": "{branch}",
        "head_repository_id": {head}, "repository_id": 7}}}}"#
  )
}

/// The files that the script deletes, and what it prints.
fn deleted(event: &str, may_delete: bool) -> (Vec<String>, String) {
  let folder = tempfile::tempdir().unwrap();
  let path = |name: &str| folder.path().join(name);
  let artifacts = [
    artifact(1, "records-a", "mine", 7),
    artifact(2, "records-b", "other", 7),
    artifact(3, "records-c", "mine", 8),
    artifact(4, "plan", "mine", 7),
    artifact(5, "records-d", "mine", 7),
  ];
  let artifacts = format!(r#"{{"artifacts": [{}]}}"#, artifacts.join(","));

  fs::write(path("gh"), GH).unwrap();
  fs::set_permissions(path("gh"), fs::Permissions::from_mode(0o755)).unwrap();
  fs::write(path("caches.json"), CACHES).unwrap();
  fs::write(path("artifacts.json"), artifacts).unwrap();

  if !may_delete {
    fs::write(path("refuse"), "").unwrap();
  }

  let programs = std::env::var("PATH").unwrap();
  let output = Command::new(SCRIPT)
    .env("PATH", format!("{}:{programs}", folder.path().display()))
    .env("GITHUB_REPOSITORY", "o/r")
    .env("GITHUB_REF", "refs/pull/1/merge")
    .env("GITHUB_EVENT_NAME", event)
    .env("RECORDS", "records-")
    .env("DEPENDENCIES", "packages-")
    .env("BRANCH", "mine")
    .output()
    .unwrap();
  assert!(output.status.success(), "{output:?}");

  let list = fs::read_to_string(path("deleted")).unwrap_or_default();
  let text = String::from_utf8(output.stdout).unwrap();
  (list.lines().map(str::to_owned).collect(), text)
}

#[test]
fn the_newest_file_of_the_branch_stays() {
  let (files, _) = deleted("pull_request", true);
  assert_eq!(files, ["caches/2", "caches/1", "artifacts/1"]);
}

#[test]
fn another_event_leaves_the_records_of_pull_requests() {
  assert_eq!(deleted("push", true).0, ["caches/2", "caches/1"]);
}

#[test]
fn without_a_permission_nothing_fails() {
  let (files, text) = deleted("pull_request", false);
  assert!(files.is_empty());
  assert!(text.contains("cannot delete files"), "{text}");
}
