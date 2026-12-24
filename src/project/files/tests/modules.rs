use std::fs;

use tempfile::TempDir;

use super::*;

fn project(files: &[(&str, &str)]) -> TempDir {
  let folder = tempfile::tempdir().unwrap();

  for (path, text) in files {
    let path = folder.path().join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
  }

  folder
}

fn found(folder: &TempDir, compiled: &[&str]) -> Vec<String> {
  let mut sources = compiled.iter().map(ToString::to_string).collect();
  add_declared(&mut sources, folder.path());

  let mut added: Vec<_> = sources.into_iter().collect();
  added.retain(|it| !compiled.contains(&it.as_str()));
  added.sort_unstable();
  added
}

#[test]
fn a_module_behind_cfg_and_its_own_modules_are_found() {
  let project = project(&[
    (
      "src/lib.rs",
      "#[cfg(windows)]\npub(crate) mod windows;\nmod used;\n",
    ),
    ("src/used.rs", "#[cfg(test)]\nmod inner;\n"),
    ("src/used/inner.rs", ""),
    ("src/windows/mod.rs", "mod pipe;\n"),
    ("src/windows/pipe.rs", ""),
  ]);

  assert_eq!(
    found(&project, &["src/lib.rs", "src/used.rs"]),
    [
      "src/used/inner.rs",
      "src/windows/mod.rs",
      "src/windows/pipe.rs"
    ]
  );
}

#[test]
fn a_file_that_no_source_declares_is_not_found() {
  let project = project(&[
    ("src/lib.rs", "// mod notes;\nlet text = \"mod other;\";\n"),
    ("src/notes.rs", ""),
    ("src/other.rs", ""),
    ("tests/fixtures/wrong.rs", ""),
  ]);

  assert!(found(&project, &["src/lib.rs"]).is_empty());
}

#[test]
fn a_module_inside_a_module_with_a_body_is_found() {
  let main = "mod common;\n\nmod orders {\n  use super::*;\n\n  \
              #[cfg(feature = \"slow\")]\n  pub mod slow;\n\n  \
              mod lines {\n    #[path = \"old.rs\"]\n    mod price;\n  }\n}\n\n\
              #[cfg(windows)]\nmod windows;\n";

  let project = project(&[
    ("tests/api/main.rs", main),
    ("tests/api/orders/slow.rs", ""),
    ("tests/api/orders/lines/old.rs", ""),
    ("tests/api/windows.rs", ""),
    // No module has these files.
    ("tests/api/slow.rs", ""),
    ("tests/api/orders/windows.rs", ""),
  ]);

  assert_eq!(
    found(&project, &["tests/api/main.rs"]),
    [
      "tests/api/orders/lines/old.rs",
      "tests/api/orders/slow.rs",
      "tests/api/windows.rs"
    ]
  );
}

#[test]
fn a_module_inside_an_ordinary_file_is_in_the_folder_of_that_file() {
  let text = "mod drivers {\n  mod remote;\n}\n";
  let project =
    project(&[("src/store.rs", text), ("src/store/drivers/remote.rs", "")]);

  let remote = ["src/store/drivers/remote.rs"];
  assert_eq!(found(&project, &["src/store.rs"]), remote);
}

#[test]
fn each_form_of_a_declaration_is_read() {
  let text = "mod a;\n  pub mod b;\npub(in crate::x) mod c;\n\
              #[path = \"tests/d.rs\"]\nmod inline {\n  mod e;\n}\nmod f;\n";
  let found = |inside: &str, module| Declaration {
    inside: inside.into(),
    module,
  };
  let name = |it: &str| Module::Name(it.to_owned());

  assert_eq!(
    declarations(text),
    [
      found("", name("a")),
      found("", name("b")),
      found("", name("c")),
      found("", Module::Path("tests/d.rs".to_owned())),
      found("inline", name("e")),
      found("", name("f")),
    ]
  );
}
