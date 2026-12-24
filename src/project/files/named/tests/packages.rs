use super::*;

#[test]
fn a_source_file_belongs_to_the_nearest_package() {
  let packages = Packages::of(&[
    ("app", "", &[""]),
    ("core", "crates/core", &["crates/core"]),
  ]);
  let owner = |source| packages.owner(source).map(String::as_str);

  assert_eq!(owner("src/lib.rs"), Some(""));
  assert_eq!(owner("crates/core/src/lib.rs"), Some("crates/core"));
  assert_eq!(owner("crates/core-more/lib.rs"), Some(""));
}

#[test]
fn a_source_file_can_be_outside_the_packages() {
  let packages = Packages::of(&[("core", "core", &["core"])]);
  assert_eq!(packages.owner("other/lib.rs"), None);
}
