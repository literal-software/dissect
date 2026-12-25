use super::*;

/// A package with a library, a program, a build script and a test.
fn package(folder: &str, is_member: bool) -> Local {
  let folder = PathBuf::from(folder);
  let file = |name: &str| folder.join(name);

  Local {
    sources: ["src/lib.rs", "src/main.rs", "build.rs", "tests/api.rs"]
      .map(file)
      .to_vec(),
    beside: vec![file("tests/api.rs")],
    folder,
    is_member,
  }
}

/// The source files that a change of this file concerns, as text.
fn stale(packages: &[Local], path: &str, is_watched: bool) -> Vec<String> {
  let sources = sources_for(packages, Path::new(path), is_watched);
  let mut names: Vec<_> = sources
    .iter()
    .map(|it| it.to_string_lossy().into_owned())
    .collect();

  names.sort_unstable();
  names
}

#[test]
fn a_file_counts_for_each_crate_of_its_package() {
  let packages = [package("/work/shop", true), package("/work/bank", true)];

  assert_eq!(
    stale(&packages, "/work/shop/migrations/2.sql", false),
    [
      "/work/shop/build.rs",
      "/work/shop/src/lib.rs",
      "/work/shop/src/main.rs",
      "/work/shop/tests/api.rs",
    ]
  );
}

#[test]
fn a_file_beside_the_library_counts_for_the_programs_there() {
  let packages = [package("/work/shop", true)];

  for folder in ["tests", "benches", "examples"] {
    let path = format!("/work/shop/{folder}/data/users.json");
    assert_eq!(stale(&packages, &path, false), ["/work/shop/tests/api.rs"]);
  }

  // A folder with a similar name is no such folder.
  let stale = stale(&packages, "/work/shop/tests-data/users.json", false);
  assert_eq!(stale.len(), 4);
}

#[test]
fn the_nearest_package_takes_the_file() {
  let packages = [package("/work", true), package("/work/crates/bank", true)];
  let stale = stale(&packages, "/work/crates/bank/data/rates.csv", false);

  assert_eq!(stale.len(), 4);
  assert!(stale.iter().all(|it| it.starts_with("/work/crates/bank/")));
}

#[test]
fn a_file_outside_every_package_counts_only_when_it_is_watched() {
  let packages = [package("/work/shop", true), package("/units", false)];
  assert!(stale(&packages, "/work/migrations/2.sql", false).is_empty());

  // The packages from other folders are not a part of the workspace.
  let stale = stale(&packages, "/work/migrations/2.sql", true);
  assert_eq!(stale.len(), 4);
  assert!(stale.iter().all(|it| it.starts_with("/work/shop/")));
}

#[test]
fn a_package_from_another_folder_takes_its_own_files() {
  let packages = [package("/work/shop", true), package("/units", false)];
  let stale = stale(&packages, "/units/table.csv", false);

  assert_eq!(stale.len(), 4);
  assert!(stale.iter().all(|it| it.starts_with("/units/")));
}

#[test]
fn cargo_follows_rust_source_and_manifests() {
  for path in ["src/cart.rs", "Cargo.toml", "Cargo.lock", "shop/Cargo.toml"] {
    assert!(is_followed(Path::new(path)), "{path}");
  }

  for path in ["migrations/2.sql", "src/footer.txt", "data/rs", "Makefile"] {
    assert!(!is_followed(Path::new(path)), "{path}");
  }
}
