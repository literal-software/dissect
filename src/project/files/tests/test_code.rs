use std::fs;

use tempfile::TempDir;

use super::*;

const LIBRARY: &str = "\
mod used;

pub fn run() {}

#[cfg(test)]
fn helper() {
  run();
}

mod inline {
  #[cfg(test)]
  mod inner;
}

#[cfg(test)]
#[path = \"checks/lib.rs\"]
mod tests;
";

fn project() -> TempDir {
  let folder = tempfile::tempdir().unwrap();
  let files = [
    (
      "Cargo.toml",
      "[package]\nname = \"my-app\"\nedition = \"2024\"\n",
    ),
    ("src/lib.rs", LIBRARY),
    ("src/used.rs", ""),
    ("src/inline/inner.rs", ""),
    ("src/checks/lib.rs", "mod more;\n"),
    ("src/checks/more.rs", ""),
    ("tests/web-api.rs", ""),
    ("tests/my_app.rs", ""),
  ];

  for (path, text) in files {
    let path = folder.path().join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
  }

  folder
}

fn read(folder: &TempDir) -> TestCode {
  let workspace = Workspace::of(folder.path());
  let mut sources = workspace.targets().into_iter().collect();
  add_declared(&mut sources, &workspace.root);
  TestCode::read(&workspace, &sources)
}

fn line(file: &str, line: u32) -> SourceLine {
  SourceLine {
    file: file.to_owned(),
    line,
  }
}

#[test]
fn an_item_behind_cfg_test_is_test_code() {
  let code = read(&project());

  assert!(code.contains(&line("src/lib.rs", 6)));
  assert!(!code.contains(&line("src/lib.rs", 3)));
  assert!(!code.contains(&line("src/used.rs", 1)));
}

#[test]
fn a_module_behind_cfg_test_and_its_own_modules_are_test_code() {
  let code = read(&project());

  for file in ["src/checks/lib.rs", "src/checks/more.rs"] {
    assert!(code.contains(&line(file, 1)), "{file}");
  }

  assert!(code.contains(&line("src/inline/inner.rs", 1)));
}

#[test]
fn the_folder_with_tests_is_test_code() {
  let code = read(&project());

  assert!(code.contains(&line("tests/web-api.rs", 1)));
  assert!(code.has_crate("web_api"));
}

#[test]
fn a_test_with_the_name_of_the_library_does_not_hide_it() {
  assert!(!read(&project()).has_crate("my_app"));
}
