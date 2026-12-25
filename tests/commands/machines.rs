//! Chooses the machines before a build.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde_json::Value;

use crate::support::Project;

const OPTIONS: [&str; 3] = ["--workspace", "--records", "records"];

/// The shards of each machine, and the estimated number of tests.
fn machines(project: &Project, more: &[&str]) -> (Vec<String>, u64) {
  let arguments = ["machines", "--max-machines", "3", "--out", "machines.json"];
  project.succeed(&[&arguments, &OPTIONS[..], more].concat());

  let text = fs::read_to_string(project.path("machines.json")).unwrap();
  fs::remove_file(project.path("machines.json")).unwrap();
  let result: Value = serde_json::from_str(&text).unwrap();
  assert!(result["libraries"].is_string(), "{text}");
  let machines = result["machines"].as_array().unwrap().iter();
  let shards = machines.map(|it| it["shards"].as_str().unwrap().to_owned());
  (shards.collect(), result["tests"].as_u64().unwrap())
}

/// Runs the shards of these machines, and gives what the runs print.
fn run(project: &Project, machines: &[String]) -> String {
  let shards = machines.iter().flat_map(|it| it.split(' '));
  shards
    .map(|shard| {
      let arguments = ["run", "--shard", shard];
      project.succeed(&[&arguments, &OPTIONS[..]].concat())
    })
    .collect()
}

#[test]
fn the_machines_follow_the_affected_tests() {
  let project = Project::new();

  // Without a record, the tests in the source count.
  let (first, tests) = machines(&project, &["--tests-per-machine", "1"]);
  assert_eq!(first.len(), 3);
  assert!(tests > 0);
  run(&project, &first);

  // Nothing changed, so no machine starts.
  assert!(machines(&project, &[]).0.is_empty());
  assert_eq!(machines(&project, &["--all"]).0.len(), 1);

  // A change of a test file concerns only the shard of its program.
  project.edit("shop/tests/cart.rs", "use ", "// A comment.\nuse ");
  let (after_test, _) = machines(&project, &["--tests-per-machine", "1"]);
  assert_eq!(after_test.len(), 1);
  assert_eq!(after_test[0].split(' ').count(), 1);
  run(&project, &after_test);

  // A change of the library concerns each shard that uses it.
  project.edit(
    "shop/src/cart.rs",
    "price).sum()",
    "price).sum::<u32>() + 0",
  );
  let (after_library, tests) = machines(&project, &[]);
  assert_eq!(after_library.len(), 1);
  assert!(tests > 0);

  // Together the shards ran every affected test.
  assert!(run(&project, &after_library).contains("to run"));
  assert!(machines(&project, &[]).0.is_empty());
}

#[test]
fn one_build_makes_the_programs_of_several_shards() {
  let project = Project::new();
  project.succeed(&["compile", "--workspace", "1/3", "3/3"]);

  for shard in ["1/3", "3/3"] {
    let output = project.dissect(&["status", "--workspace", "--shard", shard]);
    let errors = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success() && !errors.contains("Compiling"));
  }
}

#[test]
fn the_libraries_compile_once_for_all_shards() {
  let project = Project::new();
  project.succeed(&["libraries", "--workspace"]);

  let before = libraries(&project.path("target/dissect"));
  assert!(!before.is_empty());

  // The other machine has a new checkout.
  project.touch();
  project.succeed(&["compile", "--workspace", "1/3", "2/3", "3/3"]);
  assert_eq!(libraries(&project.path("target/dissect")), before);

  // Another set of test programs takes the same libraries.
  project.succeed(&["compile", "--workspace", "--test", "cart", "1/1"]);
  assert_eq!(libraries(&project.path("target/dissect")), before);

  // A run after a new build of the libraries compiles the changed tests.
  project.edit(
    "shop/src/cart.rs",
    "price).sum()",
    "price).sum::<u32>() + 1",
  );
  project.succeed(&["libraries", "--workspace"]);
  assert_ne!(libraries(&project.path("target/dissect")), before);
  let shards = ["compile", "--workspace", "1/3", "2/3", "3/3"];
  project.succeed(&shards);
  assert!(!project.dissect(&["run", "--workspace"]).status.success());
}

#[test]
fn a_library_that_does_not_compile_is_an_error() {
  let project = Project::new();
  project.succeed(&["libraries", "--workspace"]);
  project.edit("shop/src/cart.rs", "price).sum()", "price).total()");

  let output = project.dissect(&["libraries", "--workspace"]);
  let errors = String::from_utf8(output.stderr).unwrap();
  assert!(!output.status.success());
  assert!(errors.contains("no method named `total`"), "{errors}");

  // The old library must not count for the new content.
  let output = project.dissect(&["compile", "--workspace", "1/1"]);
  assert!(!output.status.success());
}

/// Each compiled library in the folder, with the time of its build.
fn libraries(folder: &Path) -> BTreeMap<PathBuf, SystemTime> {
  let mut found = BTreeMap::new();

  for entry in fs::read_dir(folder).unwrap() {
    let path = entry.unwrap().path();

    if path.is_dir() {
      found.extend(libraries(&path));
    } else if path.extension().is_some_and(|it| it == "rlib") {
      found.insert(path.clone(), path.metadata().unwrap().modified().unwrap());
    }
  }

  found
}
