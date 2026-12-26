use super::*;

fn definition(symbol: &str, references: &[&str]) -> Definition {
  Definition {
    symbol: symbol.to_owned(),
    digest: Digest::of(symbol),
    references: references.iter().map(|it| (*it).to_owned()).collect(),
    role: Role::Silent,
    source: None,
  }
}

fn summary() -> Summary {
  Summary::of(&[
    definition("a", &["b", "memcpy", "a"]),
    definition("b", &[]),
    definition("c", &["memcpy", "other"]),
  ])
}

/// The names that an item refers to.
fn references(summary: &Summary, item: usize) -> Vec<&str> {
  let numbers = summary.references(item).iter();
  numbers.map(|number| summary.name(*number)).collect()
}

#[test]
fn each_item_keeps_its_name_and_its_references() {
  let summary = summary();
  let items = summary.items().iter();
  let names: Vec<_> = items.map(|it| summary.name(it.name)).collect();

  assert_eq!(names, ["a", "b", "c"]);
  assert_eq!(references(&summary, 0), ["b", "memcpy", "a"]);
  assert!(references(&summary, 1).is_empty());
  assert_eq!(references(&summary, 2), ["memcpy", "other"]);
}

#[test]
fn each_name_is_in_the_summary_once() {
  let summary = summary();

  assert_eq!(summary.defined(), 3);
  assert_eq!(summary.names(), 5);
}

#[test]
fn the_defined_names_have_the_first_numbers() {
  let summary = summary();
  let numbers = 0..summary.names();
  let defined: Vec<_> = numbers.filter(|it| summary.defines(*it)).collect();

  assert_eq!(defined, [0, 1, 2]);
  assert_eq!(summary.into_defined().get(2), "c");
}

#[test]
fn two_items_with_one_name_share_its_number() {
  let twice = [definition("a", &["x"]), definition("a", &["y"])];
  let summary = Summary::of(&twice);

  assert_eq!(summary.defined(), 1);
  assert_eq!(summary.items()[0].name, summary.items()[1].name);
  assert_eq!(references(&summary, 1), ["y"]);
}

#[test]
fn a_summary_that_was_made_is_sound() {
  assert!(Summary::default().is_sound());
  assert!(summary().is_sound());
}

#[test]
fn numbers_without_a_name_are_not_sound() {
  let mut unknown_reference = summary();
  unknown_reference.references[0] = 9;

  let mut unknown_name = summary();
  unknown_name.items[0].name = 3;

  let mut end_past_the_list = summary();
  end_past_the_list.items[2].end = 9;

  assert!(!unknown_reference.is_sound());
  assert!(!unknown_name.is_sound());
  assert!(!end_past_the_list.is_sound());
}

#[test]
fn a_function_without_code_is_no_item() {
  let uncalled = Definition {
    role: Role::Uncalled,
    ..definition("b", &[])
  };
  let summary = Summary::of(&[definition("a", &["b"]), uncalled]);

  assert_eq!(summary.items().len(), 1);
  assert_eq!(summary.defined(), 1);
  assert!(!summary.defines(summary.references(0)[0]));
  assert_eq!(summary.uncalled[0].symbol, "b");
  assert!(summary.is_sound());
}
