use super::*;
use crate::fingerprint::Definition;

const RUN: &str = "_RNvCs1_3app3run";
const OTHER: &str = "_RNvCs1_3app5other";
const DERIVED: &str = "_RNvXCs1_3app4Note3fmt";
const GENERIC: &str = "_RINvCs2_5serde4saveCs1_3app";

fn item(symbol: &str, code: &str, role: Role, uses: &[&str]) -> Definition {
  Definition {
    symbol: symbol.to_owned(),
    digest: Digest::of(code),
    references: uses.iter().map(ToString::to_string).collect(),
    role,
    source: None,
  }
}

fn index(definitions: Vec<Definition>) -> Index {
  index_with(definitions, &Dependencies::default())
}

fn index_with(
  definitions: Vec<Definition>,
  dependencies: &Dependencies,
) -> Index {
  let summary = Summary {
    unit: String::new(),
    definitions,
    sources: Vec::new(),
    millis: 0,
  };
  Index::new(vec![summary], dependencies)
}

fn dependencies(version: &str) -> Dependencies {
  let serde = ("serde".to_owned(), Digest::of(version));
  let log = ("log".to_owned(), Digest::of("0.4"));
  [serde, log].into_iter().collect()
}

fn digest_of(index: &Index, symbol: &str) -> Digest {
  index.by_name(&symbol::normalize(symbol)).unwrap().digest
}

/// `run` uses generic code of a dependency, which uses a derived impl.
fn app(derived: &str) -> Index {
  index(vec![
    item(RUN, "run", Role::Counted, &[GENERIC]),
    item(OTHER, "other", Role::Counted, &[RUN]),
    item(GENERIC, "save", Role::Silent, &[DERIVED]),
    item(DERIVED, derived, Role::Silent, &[]),
  ])
}

#[test]
fn a_change_of_derived_code_reaches_the_function_that_uses_it() {
  let (before, after) = (app("title"), app("name"));

  assert_ne!(digest_of(&before, RUN), digest_of(&after, RUN));
  let run = after.by_name("_RNvC3app3run").unwrap();
  assert_eq!(run.own, Digest::of("run"));
}

#[test]
fn a_change_stops_at_a_counted_function() {
  let (before, after) = (app("title"), app("name"));
  assert_eq!(digest_of(&before, OTHER), digest_of(&after, OTHER));
}

#[test]
fn a_function_lists_the_uncounted_code_of_the_workspace() {
  let index = app("title");
  let run = index.by_name("_RNvC3app3run").unwrap();

  assert_eq!(run.silent, [symbol::readable(DERIVED)]);
  assert_eq!(index.silent().len(), 1);
}

#[test]
fn a_changed_dependency_reaches_the_functions_that_call_it() {
  let app = |version: &str| {
    let parse = "_RNvCs3_5serde5parse";
    let definitions = vec![
      item(RUN, "run", Role::Counted, &[parse]),
      item(OTHER, "other", Role::Counted, &["_RNvCs4_4core3add"]),
    ];
    index_with(definitions, &dependencies(version))
  };
  let (before, after) = (app("1.0.1"), app("1.0.2"));

  assert_ne!(digest_of(&before, RUN), digest_of(&after, RUN));
  assert_eq!(digest_of(&before, OTHER), digest_of(&after, OTHER));

  let run = after.by_name("_RNvC3app3run").unwrap();
  assert_eq!(run.silent, ["the dependency serde"]);
}

#[test]
fn a_cycle_of_uncounted_code_changes_as_one() {
  let cycle = |code: &str| {
    index(vec![
      item(RUN, "run", Role::Counted, &["a"]),
      item("a", "a", Role::Silent, &["b"]),
      item("b", code, Role::Silent, &["a"]),
    ])
  };

  assert_ne!(digest_of(&cycle("b"), RUN), digest_of(&cycle("c"), RUN));
}

#[test]
fn one_name_in_two_crates_changes_when_either_does() {
  let pair = |second: &str| {
    index(vec![
      item(RUN, "run", Role::Counted, &[]),
      item("_RNvCs9_3app3run", second, Role::Counted, &[]),
    ])
  };

  assert_eq!(pair("test build").functions.len(), 1);
  assert_ne!(digest_of(&pair("x"), RUN), digest_of(&pair("y"), RUN));
}

#[test]
fn the_startup_covers_what_a_constructor_uses() {
  let with_setup = |setup: &str| {
    index(vec![
      item("init", "init", Role::Startup, &["setup"]),
      item("setup", setup, Role::Silent, &[]),
    ])
    .startup()
  };

  assert_ne!(with_setup("a"), with_setup("b"));
}

#[test]
fn a_profile_reference_finds_its_function() {
  let index = app("title");
  let id = index.by_reference(reference_of(RUN)).unwrap();

  assert_eq!(index.function(id).name, "_RNvC3app3run");
  assert_eq!(index.by_reference(7), None);
}
