use super::*;
use crate::fingerprint::Digest;

fn function(path: &str, file: Option<&str>) -> Function {
  Function {
    name: path.to_owned(),
    readable: path.to_owned(),
    own: Digest::of(path),
    digest: Digest::of(path),
    source: file.map(|file| SourceLine {
      file: file.to_owned(),
      line: 1,
    }),
    silent: Vec::new(),
    ignored: false,
  }
}

/// Whether the function counts in a project with these tests.
fn counts(tests: &[(&str, &str)], path: &str, file: Option<&str>) -> bool {
  let tests = tests.iter();
  let tests = tests.map(|(program, name)| TestId::new(program, name));
  let code = TestCode::default();
  Product::new(&code, "target", &tests.collect())
    .contains(&function(path, file))
}

#[test]
fn a_test_and_its_closures_do_not_count() {
  let tests = [("my-app", "cart::adds")];

  assert!(!counts(&tests, "my_app::cart::adds", None));
  assert!(!counts(&tests, "my_app::cart::adds::{closure#0}", None));
  assert!(counts(&tests, "my_app::cart::adds_all", None));
  assert!(counts(&tests, "my_app::cart::add", None));
}

#[test]
fn a_module_with_only_tests_does_not_count() {
  let tests = [("app", "cart::tests::adds")];

  assert!(!counts(&tests, "app::cart::tests::item", None));
  assert!(!counts(&tests, "<app::cart::tests::Item>::new", None));
  assert!(counts(&tests, "app::cart::add", None));
}

#[test]
fn a_test_of_another_program_has_no_function_in_the_library() {
  let tests = [("app::cart", "total"), ("app::bin/tool", "reads")];

  assert!(counts(&tests, "app::total", None));
  assert!(counts(&tests, "cart::total", None));
  assert!(!counts(&tests, "tool::reads", None));
}

#[test]
fn code_from_outside_the_workspace_does_not_count() {
  let library = "/rustc/0a1b/library/std/src/thread/local.rs";

  assert!(!counts(&[], "app::KEY::init", Some(library)));
  assert!(!counts(&[], "app::shared", Some("../shared/src/lib.rs")));
  assert!(!counts(&[], "app::made", Some("target/debug/out/made.rs")));
  assert!(counts(&[], "app::aim", Some("src/target/aim.rs")));
}
