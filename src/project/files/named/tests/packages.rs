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

#[test]
fn a_program_owns_its_folder_or_its_file() {
  let packages = Packages::of(&[("app", "", &[""])])
    .with_program("app::api", "tests/api")
    .with_program("app::cart", "tests/cart.rs");
  let program = |name: &str| Some(Owner::Program(name.to_owned()));

  assert_eq!(packages.owner("tests/api/user.rs"), program("app::api"));
  assert_eq!(packages.owner("tests/cart.rs"), program("app::cart"));

  let shared = Some(Owner::Package(String::new()));
  assert_eq!(packages.owner("tests/common/mod.rs"), shared);
}
