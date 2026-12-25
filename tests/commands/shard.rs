//! Compiles the test programs on several machines.

use std::collections::BTreeSet;

use crate::support::Project;

const SHARDS: [&str; 3] = ["1/3", "2/3", "3/3"];

/// The tests that each shard would run.
fn selected(project: &Project) -> Vec<BTreeSet<String>> {
  let shards = SHARDS.iter();
  shards
    .map(|shard| project.selected_by(&["--workspace", "--shard", shard]))
    .collect()
}

#[test]
fn the_shards_run_each_affected_test_once() {
  let project = Project::new();
  let all = project.selected_by(&["--workspace"]);

  // Without a record, every test is in exactly one shard.
  let shards = selected(&project);
  assert!(shards.iter().all(|it| !it.is_empty()));
  assert_eq!(shards.iter().map(BTreeSet::len).sum::<usize>(), all.len());
  assert_eq!(joined(&shards), all);

  for shard in SHARDS {
    project.succeed(&["run", "--workspace", "--shard", shard]);
  }

  project.succeed(&["run", "--workspace"]);
  assert!(joined(&selected(&project)).is_empty());

  // Together they select what one machine selects.
  project.edit(
    "shop/src/cart.rs",
    "price).sum()",
    "price).sum::<u32>() + 1",
  );
  let affected = project.selected_by(&["--workspace"]);
  assert!(!affected.is_empty());
  assert_eq!(joined(&selected(&project)), affected);
}

#[test]
fn too_many_shards_are_an_error() {
  let project = Project::new();
  let output = project.dissect(&["status", "--shard", "1/99"]);
  assert!(!output.status.success());

  let errors = String::from_utf8(output.stderr).unwrap();
  assert!(errors.contains("99 machines are too many"), "{errors}");
}

/// Joins the tests of all shards.
fn joined(shards: &[BTreeSet<String>]) -> BTreeSet<String> {
  shards.iter().flatten().cloned().collect()
}
