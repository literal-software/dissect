use super::*;

fn with_package(name: &str) -> BuildOptions {
  BuildOptions {
    package: vec![name.to_owned()],
    ..Default::default()
  }
}

#[test]
fn each_runner_gets_its_own_profile_flag() {
  let options = BuildOptions {
    cargo_profile: Some("ci".to_owned()),
    ..Default::default()
  };

  assert_eq!(options.for_cargo(), ["--profile", "ci"]);
  assert_eq!(options.for_nextest(), ["--cargo-profile", "ci"]);
}

#[test]
fn each_build_has_its_own_folder() {
  assert_eq!(BuildOptions::default().folder(), "default");
  assert_ne!(with_package("a").folder(), with_package("b").folder());
}

#[test]
fn a_locked_build_uses_the_same_folder() {
  let locked = BuildOptions {
    locked: true,
    ..with_package("a")
  };
  assert_eq!(locked.folder(), with_package("a").folder());
}

#[test]
fn a_build_with_function_names_uses_the_same_record() {
  let named = BuildOptions {
    function_names: true,
    ..Default::default()
  };
  assert_eq!(named.folder(), "default");
}

#[test]
fn a_build_of_some_programs_uses_the_same_folder() {
  let some = BuildOptions {
    lib: true,
    test: vec!["api".to_owned()],
    ..with_package("a")
  };

  assert_eq!(some.programs(), [vec!["--lib"], vec!["--test", "api"]]);
  assert_eq!(some.for_cargo(), with_package("a").for_cargo());
  assert_eq!(some.folder(), with_package("a").folder());
}

#[test]
fn the_scope_has_the_packages_the_features_and_the_profile() {
  let options = BuildOptions {
    features: vec!["a/extra".to_owned()],
    cargo_profile: Some("ci".to_owned()),
    workspace: true,
    ..with_package("a")
  };
  let scope = options.scope();

  for part in ["a", "a/extra", "ci", "--workspace"] {
    assert!(scope.iter().any(|it| it == part), "{part}");
  }

  assert_ne!(scope, with_package("a").scope());
}

#[test]
fn a_locked_build_has_the_same_scope() {
  let locked = BuildOptions {
    locked: true,
    ..with_package("a")
  };
  assert_eq!(locked.scope(), with_package("a").scope());
}
