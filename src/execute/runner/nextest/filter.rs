//! Turns a list of tests into nextest filter expressions.

use std::collections::{BTreeMap, BTreeSet};

use crate::record::TestId;

/// Linux takes at most 128 KiB in one argument.
const ARGUMENT_LIMIT: usize = 100_000;

/// The size of all arguments together. macOS takes at most 1 MiB, with the
/// environment.
const TOTAL_LIMIT: usize = 600_000;

/// The expressions that select these tests. nextest runs a test that any of
/// them selects.
///
/// A selection that is too long for a command line gets shorter: the
/// programs with the most tests run as a whole.
pub(super) fn expressions<'a>(
  tests: impl IntoIterator<Item = &'a TestId>,
) -> Vec<String> {
  let mut programs: BTreeMap<&str, Vec<String>> = BTreeMap::new();

  for test in tests {
    let names = programs.entry(&test.program).or_default();
    names.push(format!("test(={})", escaped(&test.name)));
  }

  shorten(&mut programs);
  programs
    .iter()
    .flat_map(|(id, names)| program(id, names))
    .collect()
}

/// The options that select the programs with these tests.
pub(super) fn programs(tests: &BTreeSet<TestId>) -> Vec<String> {
  let ids: BTreeSet<_> = tests.iter().map(|it| &it.program).collect();
  let option = |id: &String| format!("--filterset=binary_id(={})", escaped(id));
  ids.into_iter().map(option).collect()
}

/// Empties the longest lists until the rest fits. An empty list stands for
/// the whole program.
fn shorten(programs: &mut BTreeMap<&str, Vec<String>>) {
  loop {
    let sizes = programs.iter().map(|(id, names)| (size(names), *id));
    let total: usize = sizes.clone().map(|(size, _)| size).sum();

    let Some((_, longest)) = sizes.max().filter(|_| total > TOTAL_LIMIT) else {
      return;
    };

    programs.insert(longest, Vec::new());
  }
}

/// The expressions for one program.
fn program(id: &str, names: &[String]) -> Vec<String> {
  let id = format!("binary_id(={})", escaped(id));

  if names.is_empty() {
    return vec![id];
  }

  parts(names)
    .into_iter()
    .map(|part| format!("{id} & ({})", part.join(" | ")))
    .collect()
}

/// Splits the names so that each part fits in one argument.
fn parts(names: &[String]) -> Vec<&[String]> {
  let mut parts = Vec::new();
  let mut rest = names;

  while !rest.is_empty() {
    let mut length = 0;
    let fits = rest
      .iter()
      .take_while(|name| {
        length += name.len() + 3;
        length <= ARGUMENT_LIMIT
      })
      .count();

    let (part, after) = rest.split_at(fits.max(1));
    parts.push(part);
    rest = after;
  }

  parts
}

fn size(names: &[String]) -> usize {
  names.iter().map(|name| name.len() + 3).sum()
}

/// Escapes the characters that end a name in an expression.
fn escaped(name: &str) -> String {
  let mut text = String::with_capacity(name.len());

  for character in name.chars() {
    if matches!(character, '\\' | ')' | ',') {
      text.push('\\');
    }

    text.push(character);
  }

  text
}

#[cfg(test)]
#[path = "tests/filter.rs"]
mod tests;
