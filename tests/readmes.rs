//! Checks that the README of each folder names everything in the folder.

use std::fs;
use std::path::{Path, PathBuf};

/// The folders to check, with all folders inside them.
const CHECKED: [&str; 5] =
  ["src", "tests/commands", "docs", "actions", "demo/crates"];

#[test]
fn each_readme_names_every_file_of_its_folder() {
  let root = Path::new(env!("CARGO_MANIFEST_DIR"));
  let folders = CHECKED.map(|name| root.join(name));

  let mut missing = Vec::new();

  // A published package has no `actions` and no `demo`.
  for folder in folders.into_iter().filter(|folder| folder.exists()) {
    check(&folder, &mut missing);
  }

  assert!(missing.is_empty(), "not in a README: {missing:#?}");
}

fn check(folder: &Path, missing: &mut Vec<PathBuf>) {
  let readme = fs::read_to_string(folder.join("README.md"))
    .unwrap_or_else(|_| panic!("{} has no README", folder.display()));

  for entry in fs::read_dir(folder).unwrap() {
    let path = entry.unwrap().path();
    let name = path.file_name().unwrap().to_string_lossy();
    let is_named = readme.contains(&format!("]({name})"))
      || readme.contains(&format!("]({name}/)"));

    // The README of `src` explains the names of the unit tests.
    if !is_named && name != "README.md" && !name.ends_with("_tests.rs") {
      missing.push(path.clone());
    }

    if path.is_dir() {
      check(&path, missing);
    }
  }
}
