//! Counts the tests that have no record yet.

use std::path::Path;

/// The last part of the attributes that make a function a test.
const ATTRIBUTES: [&str; 3] = ["test", "rstest", "test_case"];

/// The number of test attributes in these files, relative to the root. A file
/// that cannot be read has none.
pub(crate) fn count_tests<'a>(
  root: &Path,
  files: impl Iterator<Item = &'a str>,
) -> usize {
  files
    .filter(|file| file.ends_with(".rs"))
    .filter_map(|file| std::fs::read_to_string(root.join(file)).ok())
    .map(|text| text.lines().filter(|line| is_test(line)).count())
    .sum()
}

/// Whether the line starts an attribute such as `#[tokio::test(..)]`.
fn is_test(line: &str) -> bool {
  let attribute = line.trim_start().strip_prefix("#[");
  let end = attribute.and_then(|it| it.find(['(', ']']));
  let path = attribute.zip(end).map(|(it, end)| &it[..end]);
  let name = path.and_then(|it| it.rsplit("::").next());
  name.is_some_and(|it| ATTRIBUTES.contains(&it))
}

#[cfg(test)]
#[path = "tests/unknown.rs"]
mod tests;
