//! Finds the item that comes after a line, such as a comment or an attribute.

use std::ops::RangeInclusive;

/// The lines of the items that come after a mark, from 1. The line of the mark
/// is the first of them.
pub(crate) fn items_after(
  text: &str,
  is_mark: impl Fn(&str) -> bool,
) -> Vec<RangeInclusive<usize>> {
  let lines: Vec<_> = text.lines().collect();
  let marks = lines
    .iter()
    .enumerate()
    .filter(|(_, line)| is_mark(line.trim()));

  marks
    .filter_map(|(mark, line)| {
      let end = end_of_item(&lines[mark + 1..], indentation(line))?;
      Some(mark + 1..=mark + 2 + end)
    })
    .collect()
}

/// The position of the last line of the item that comes next. rustfmt gives
/// the closing brace the indentation of the item.
fn end_of_item(lines: &[&str], item: usize) -> Option<usize> {
  let start = lines.iter().position(|it| starts_item(it.trim()))?;
  let first = lines[start].trim_end();

  if first.ends_with(['}', ';']) {
    return Some(start);
  }

  let ends = |it: &&str| indentation(it) == item && it.trim().starts_with('}');
  lines[start..].iter().position(ends).map(|end| start + end)
}

/// Comments and attributes can come before the item.
fn starts_item(line: &str) -> bool {
  !line.is_empty() && !line.starts_with("//") && !line.starts_with('#')
}

fn indentation(line: &str) -> usize {
  line.len() - line.trim_start().len()
}
