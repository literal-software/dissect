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

/// A test that passes only when the library has each file of the folder.
const SAME_AS_THE_FOLDER: &str = "
#[test]
fn the_library_has_each_offer() {
  let files = std::fs::read_dir(\"offers\").unwrap().count();
  assert_eq!(shop::offers().len(), files);
}
";

/// A test that passes only when the library has the first file alone.
const ONE_OFFER: &str = "
#[test]
fn the_library_has_one_offer() {
  assert_eq!(shop::offers(), [\"spring.txt\"]);
}
";

/// Adds a folder with one file, a function with the names of its files, and
/// a test. `call` is the macro that reads the folder at compile time.
fn add_offers(project: &Project, call: &str, test: &str) {
  let function =
    format!("\npub fn offers() -> &'static [&'static str] {{\n  {call}\n}}\n");

  fs::create_dir(project.path("shop/offers")).unwrap();
  fs::write(project.path("shop/offers/spring.txt"), "10\n").unwrap();
  append(project, "shop/src/lib.rs", &function);
  append(project, "shop/tests/cart.rs", test);
}

fn append(project: &Project, file: &str, text: &str) {
  let path = project.path(file);
  let before = fs::read_to_string(&path).unwrap();
  fs::write(path, before + text).unwrap();
}

/// The libraries of the crate `shop` in the folder of the build.
fn shop_libraries(project: &Project) -> BTreeMap<PathBuf, SystemTime> {
  let mut found = libraries(&project.path("target/dissect"));
  found.retain(|path, _| {
    let name = path.file_name().unwrap().to_string_lossy();
    name.starts_with("libshop")
  });
  found
}

#[test]
fn a_new_file_for_a_macro_compiles_the_library_on_each_machine() {
  let project = Project::new();
  let call = "labels::file_names!(\"offers\")";
  add_offers(&project, call, SAME_AS_THE_FOLDER);
  project.succeed(&["libraries", "--workspace"]);
  let before = shop_libraries(&project);

  // The change has a new file and no source code. The other machine has a
  // new checkout and the libraries of the first one.
  fs::write(project.path("shop/offers/summer.txt"), "20\n").unwrap();
  project.touch();
  project.succeed(&["compile", "--workspace", "1/1"]);
  assert_ne!(shop_libraries(&project), before);

  let text = project.succeed(&["run", "--workspace"]);
  assert!(text.contains("to run"), "{text}");
}

#[test]
fn a_new_file_for_a_macro_compiles_the_saved_libraries_again() {
  let project = Project::new();
  add_offers(&project, "labels::file_names!()", ONE_OFFER);
  project.succeed(&["libraries", "--workspace"]);
  let before = shop_libraries(&project);

  // No string in the source code names the folder.
  fs::write(project.path("shop/offers/summer.txt"), "20\n").unwrap();
  project.touch();
  project.succeed(&["libraries", "--workspace"]);
  assert_ne!(shop_libraries(&project), before);

  // The test fails, because the library has both files.
  project.succeed(&["compile", "--workspace", "1/1"]);
  let text = project.crash(&["run", "--workspace"]);
  assert!(text.contains("the_library_has_one_offer"), "{text}");
}

#[test]
fn a_new_file_for_a_macro_selects_the_tests_of_its_function() {
  let project = Project::new();
  add_offers(&project, "labels::file_names!()", ONE_OFFER);
  project.succeed(&["run", "--workspace"]);

  fs::write(project.path("shop/offers/summer.txt"), "20\n").unwrap();
  project.touch();
  project.succeed(&["plan", "--workspace", "--new-checkout"]);

  let plan = fs::read(project.path("dissect-plan/plan.json")).unwrap();
  let plan: Value = serde_json::from_slice(&plan).unwrap();
  assert_eq!(plan["selected"], 1, "{plan}");
}

#[test]
fn a_new_file_beside_the_library_keeps_the_library() {
  let project = Project::new();
  project.succeed(&["libraries", "--workspace"]);
  let before = libraries(&project.path("target/dissect"));

  // The settings ignore the second file, and no package has the third.
  fs::write(project.path("shop/tests/sample.txt"), "1\n").unwrap();
  fs::write(project.path("shop/NOTES.md"), "A note.\n").unwrap();
  fs::write(project.path("sample.txt"), "1\n").unwrap();
  project.touch();
  project.succeed(&["compile", "--workspace", "1/1"]);
  assert_eq!(libraries(&project.path("target/dissect")), before);
}

#[test]
fn a_watched_file_outside_the_packages_compiles_each_crate() {
  let project = Project::new();
  project.edit(
    "Cargo.toml",
    "ignore = [",
    "watch = [\"offers/**\"]\nignore = [",
  );
  project.succeed(&["libraries", "--workspace"]);
  let before = shop_libraries(&project);

  fs::create_dir(project.path("offers")).unwrap();
  fs::write(project.path("offers/summer.txt"), "20\n").unwrap();
  project.touch();
  project.succeed(&["compile", "--workspace", "1/1"]);
  assert_ne!(shop_libraries(&project), before);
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
