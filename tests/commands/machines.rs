//! Chooses the machines before a build.

use std::fs;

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
  assert!(result["dependencies"].is_string(), "{text}");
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
fn the_packages_from_outside_compile_alone() {
  let project = Project::new();
  let text = project.succeed(&["dependencies", "--workspace"]);
  assert!(text.contains("from outside the workspace"), "{text}");

  // The build of the tests compiles the crates that were refused.
  project.succeed(&["run", "--workspace"]);
  assert!(project.selected_by(&["--workspace"]).is_empty());
}
