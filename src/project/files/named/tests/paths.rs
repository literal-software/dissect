use super::*;

/// Whether a literal in the source file of a crate names the file.
fn names(literal: &str, path: &str) -> bool {
  let text = format!("read(\"{literal}\")");
  let source = "crates/app/tests/files.rs";
  Paths::in_source(source, "crates/app", &text).contains(path)
}

#[test]
fn a_path_can_start_at_the_file_the_package_or_the_workspace() {
  assert!(names("data/a.txt", "crates/app/tests/data/a.txt"));
  assert!(names("data/a.txt", "crates/app/data/a.txt"));
  assert!(names("data/a.txt", "data/a.txt"));
  assert!(names("../../other/a.txt", "crates/other/a.txt"));
  assert!(names("/data/a.txt", "crates/app/data/a.txt"));
}

#[test]
fn a_folder_names_the_files_in_it() {
  assert!(names("data", "crates/app/data/more/a.txt"));
  assert!(!names("data", "crates/app/data.txt"));
  assert!(!names("data", "crates/other/data/a.txt"));
}

#[test]
fn a_file_name_matches_in_every_folder() {
  assert!(names("a.txt", "crates/other/data/a.txt"));
  assert!(names("data/a.txt", "crates/other/data/a.txt"));
  assert!(!names("a.txt", "crates/other/data/b-a.txt"));
}

#[test]
fn a_placeholder_leaves_the_folder_and_the_end() {
  assert!(names("data/{name}.json", "crates/app/data/a.json"));
  assert!(names("tests/ui/*.rs", "crates/app/tests/ui/a.rs"));
  assert!(names("{folder}/a.json", "crates/other/a.json"));
  assert!(!names("{name}.json", "crates/app/data/a.json"));
}

#[test]
fn a_word_names_no_package_beside_this_one() {
  assert!(!names("core", "crates/core/gate.toml"));
  assert!(names("../core", "crates/core/gate.toml"));
}

#[test]
fn a_text_names_no_file() {
  for literal in ["", ".", "..", "/", "not found: a.txt", "../../../../a"] {
    assert!(!names(literal, "crates/app/data/a.txt"), "{literal}");
  }
}
