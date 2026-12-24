use super::*;

/// The first and the last line of each marked item.
fn items(text: &str) -> Vec<(usize, usize)> {
  let items = marked_items(text).into_iter();
  items.map(RangeInclusive::into_inner).collect()
}

#[test]
fn a_mark_covers_a_function_with_its_attributes() {
  let text = "\
fn before() {}

// dissect: ignore
/// Writes a line.
#[inline]
pub fn write(
  text: &str,
) {
  if text.is_empty() {
    return;
  }
}

fn after() {}
";
  assert_eq!(items(text), [(3, 12)]);
}

#[test]
fn a_mark_covers_a_whole_block() {
  let text = "\
mod a {
  // dissect: ignore
  impl Log {
    fn one() {
    }

    fn two() {}
  }

  fn after() {}
}
";
  assert_eq!(items(text), [(2, 8)]);
}

#[test]
fn an_item_can_have_one_line() {
  assert_eq!(items("// dissect: ignore\nfn a() {}\nfn b() {}"), [(1, 2)]);
}

#[test]
fn a_mark_without_an_item_covers_nothing() {
  assert!(items("fn a() {}\n// dissect: ignore\n").is_empty());
  assert!(items("// dissect: ignore\nfn a() {\n  1").is_empty());
}

#[test]
fn another_comment_is_no_mark() {
  assert!(items("// dissect: ignored\nfn a() {}").is_empty());
  assert!(items("let a = 1; // dissect: ignore\nfn a() {}").is_empty());
}
