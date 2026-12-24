use super::*;

/// `app` uses `core`. `tools` stands alone and names the file `gate.toml`.
fn named() -> Named {
  let packages = Packages::of(&[
    ("app", "app", &["app", "core"]),
    ("core", "core", &["core"]),
    ("tools", "tools", &["tools"]),
  ])
  .with_program("app::api", "app/tests/api/user.rs");
  let found = [
    ("core", "core/src/lib.rs", "\"prices.csv\""),
    ("tools", "tools/src/main.rs", "\"gate.toml\""),
    ("", "other/lib.rs", "\"other.txt\""),
    ("app", "app/tests/api/user.rs", "\"user.json\""),
  ]
  .map(|(folder, source, text)| {
    (
      packages.owner(source),
      Paths::in_source(source, folder, text),
    )
  });

  Named::new(packages, found.into())
}

fn is_reached(path: &str, program: &str, ran: &[&str]) -> bool {
  let (named, test) = (named(), TestId::new(program, "first"));
  named.by(path).iter().any(|it| it.is_reached_by(&test, ran))
}

#[test]
fn a_file_belongs_to_the_packages_that_use_the_naming_one() {
  assert!(is_reached("core/prices.csv", "core", &[]));
  assert!(is_reached("core/prices.csv", "app", &[]));
  assert!(!is_reached("core/prices.csv", "tools", &[]));
  assert!(!is_reached("app/gate.toml", "app", &[]));
}

#[test]
fn a_file_that_one_test_program_names_belongs_to_it() {
  assert!(is_reached("app/user.json", "app::api", &[]));
  assert!(!is_reached("app/user.json", "app", &[]));
  assert!(!is_reached("app/user.json", "app::other", &[]));

  // The other program can contain a file from the folder.
  let ran = ["app/tests/api/user.rs"];
  assert!(is_reached("app/user.json", "app::other", &ran));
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
