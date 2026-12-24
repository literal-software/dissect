use super::*;

fn id_of(line: &str, package: &str) -> OsString {
  let arguments: Vec<_> = line.split(' ').map(OsString::from).collect();
  let result = with_stable_id(&arguments, OsStr::new(package));

  assert_eq!(result.len(), arguments.len());
  result.last().unwrap().clone()
}

#[test]
fn the_metadata_of_cargo_has_no_effect() {
  let one = id_of("--crate-name app -C metadata=1a", "app");
  let other = id_of("--crate-name app -C metadata=2b", "app");

  assert_eq!(one, other);
}

#[test]
fn packages_and_test_programs_differ() {
  let library = id_of("--crate-name app -C metadata=1a", "app");
  let tests = id_of("--crate-name app --test -C metadata=1a", "app");
  let other = id_of("--crate-name app -C metadata=1a", "other");

  assert_ne!(library, tests);
  assert_ne!(library, other);
}
