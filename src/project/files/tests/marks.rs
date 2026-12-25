use std::fs;

use super::*;

/// Whether a package has a mark when this file is in it.
fn is_marked_by(file: &str, text: &str) -> bool {
  let folder = tempfile::tempdir().unwrap();
  let manifest = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n";
  let path = folder.path().join(file);

  fs::write(folder.path().join("Cargo.toml"), manifest).unwrap();
  fs::create_dir(folder.path().join("src")).unwrap();
  fs::write(folder.path().join("src/lib.rs"), "mod log;\n").unwrap();
  fs::write(path, text).unwrap();

  Workspace::of(folder.path()).has_marks()
}

#[test]
fn a_mark_in_a_source_file_is_found() {
  let text = "mod a {\n  // dissect: ignore\n  fn b() {}\n}\n";
  assert!(is_marked_by("src/log.rs", text));
}

#[test]
fn a_workspace_without_a_mark_has_none() {
  assert!(!is_marked_by("src/log.rs", "// A log.\nfn b() {}\n"));
  assert!(!is_marked_by("README.md", MARK));
}
