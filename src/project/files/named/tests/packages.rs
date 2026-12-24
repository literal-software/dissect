use super::*;

#[test]
fn a_source_file_belongs_to_the_nearest_package() {
  let packages = Packages::of(&[
    ("app", "", &[""]),
    ("core", "crates/core", &["crates/core"]),
  ]);
  let owner = |source| packages.folder(source).map(String::as_str);

  assert_eq!(owner("src/lib.rs"), Some(""));
  assert_eq!(owner("crates/core/src/lib.rs"), Some("crates/core"));
  assert_eq!(owner("crates/core-more/lib.rs"), Some(""));
}

#[test]
fn a_source_file_can_be_outside_the_packages() {
  let packages = Packages::of(&[("core", "core", &["core"])]);
  assert_eq!(packages.owner("other/lib.rs"), None);
}

/// The owner of a file in a package with the program `api`.
fn owner_in_api(file: &str, more: &[(&str, &str)]) -> Option<Owner> {
  let folder = tempfile::tempdir().unwrap();
  let sources = [
    (
      "Cargo.toml",
      "[package]\nname = \"app\"\nedition = \"2024\"\n",
    ),
    ("src/lib.rs", ""),
    (
      "tests/api.rs",
      "mod common;\n#[path = \"api/user.rs\"]\nmod user;\n",
    ),
    ("tests/api/user.rs", ""),
    ("tests/common/mod.rs", ""),
  ];

  for (path, text) in sources.iter().chain(more) {
    let path = folder.path().join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
  }

  Packages::read(&Workspace::of(folder.path()))
    .unwrap()
    .owner(file)
}

#[test]
fn a_file_belongs_to_the_only_program_that_declares_it() {
  let api = Some(Owner::Program("app::api".to_owned()));

  assert_eq!(owner_in_api("tests/api.rs", &[]), api);
  assert_eq!(owner_in_api("tests/api/user.rs", &[]), api);
}

#[test]
fn a_shared_file_belongs_to_the_package() {
  let package = Some(Owner::Package(String::new()));
  let cart = [("tests/cart.rs", "mod common;\n")];
  assert_eq!(owner_in_api("tests/common/mod.rs", &cart), package);

  let path = "#[path = \"../tests/api/user.rs\"]\nmod user;\n";
  let lib = [("src/lib.rs", path)];
  assert_eq!(owner_in_api("tests/api/user.rs", &lib), package);
  assert_eq!(owner_in_api("tests/unknown.rs", &[]), package);
}
