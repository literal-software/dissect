use super::*;

/// `app` uses `core`. `tools` stands alone and names the file `gate.toml`.
fn named() -> Named {
  let packages = Packages::of(&[
    ("app", "app", &["app", "core"]),
    ("core", "core", &["core"]),
    ("tools", "tools", &["tools"]),
  ]);
  let found = [
    (Some("core"), "core/src/lib.rs", "\"prices.csv\""),
    (Some("tools"), "tools/src/main.rs", "\"gate.toml\""),
    (None, "other/lib.rs", "\"other.txt\""),
  ]
  .map(|(owner, source, text)| {
    let paths = Paths::in_source(source, owner.unwrap_or_default(), text);
    (owner.map(str::to_owned), paths)
  });

  Named::new(packages, found.into())
}

fn is_reached(path: &str, package: &str, ran: &[&str]) -> bool {
  let named = named();
  named
    .by(path)
    .iter()
    .any(|it| it.is_reached_by(package, ran))
}

#[test]
fn a_file_belongs_to_the_packages_that_use_the_naming_one() {
  assert!(is_reached("core/prices.csv", "core", &[]));
  assert!(is_reached("core/prices.csv", "app", &[]));
  assert!(!is_reached("core/prices.csv", "tools", &[]));
  assert!(!is_reached("app/gate.toml", "app", &[]));
}

#[test]
fn a_test_can_start_a_program_of_another_package() {
  assert!(is_reached("app/gate.toml", "app", &["tools/src/main.rs"]));
}

#[test]
fn a_source_file_outside_the_packages_belongs_to_all() {
  assert!(is_reached("other.txt", "tools", &[]));
}

#[test]
fn a_file_of_a_test_library_belongs_to_its_package() {
  let named = named();

  for file in [
    "core/src/snapshots/core__total.snap",
    "core/proptest-regressions/lib.txt",
    "core/src/lib.proptest-regressions",
  ] {
    assert!(named.is_kept_for("core", file), "{file}");
    assert!(!named.is_kept_for("app", file), "{file}");
  }

  assert!(!named.is_kept_for("core", "core/notes.txt"));
}

#[test]
fn a_file_that_nothing_names_belongs_to_none() {
  assert!(named().by("notes.txt").is_empty());
}
