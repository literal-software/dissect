//! The parts of a readable path, such as `<app::List<u8>>::add::<u8>`.

/// The path without the arguments of generic functions, types and traits.
pub(super) fn without_arguments(path: &str) -> String {
  strip(path, |before| {
    before.ends_with("::") || before.ends_with(is_name)
  })
}

/// The path without the arguments of generic functions. Those of a type can
/// tell one `impl` from another, so they stay.
pub(super) fn without_function_arguments(path: &str) -> String {
  strip(path, |before| before.ends_with("::"))
}

/// The function that contains this closure, if the path is that of a closure.
pub(super) fn around_closure(path: &str) -> Option<&str> {
  let (outer, number) = path.strip_suffix('}')?.rsplit_once("::{closure#")?;
  let is_number = number.bytes().all(|it| it.is_ascii_digit());
  is_number.then_some(outer)
}

/// The path with the trait in place of the type:
/// `app::Shape::area` for `<app::Square as app::Shape>::area`.
pub(super) fn of_trait(path: &str) -> String {
  let plain = without_arguments(path);
  let inside = plain.strip_prefix('<');
  let method = inside.and_then(|it| it.rsplit_once(" as "));

  match method {
    Some((_, method)) => method.replacen('>', "", 1),
    None => plain,
  }
}

/// The last name of the path, with the closures in it.
pub(super) fn name_in_source(path: &str) -> &str {
  let closures = std::iter::successors(Some(path), |it| around_closure(it));
  let function = closures.last().unwrap_or(path);
  let start = function.rfind("::").map_or(0, |at| at + 2);
  &path[start..]
}

/// Removes each list in angle brackets when the text before it passes the
/// test.
fn strip(path: &str, is_list: impl Fn(&str) -> bool) -> String {
  let mut plain = String::with_capacity(path.len());
  let mut rest = path;

  while let Some(start) = rest.find('<') {
    let (before, list) = rest.split_at(start);
    plain.push_str(before);

    if is_list(&plain) {
      plain.truncate(plain.trim_end_matches("::").len());
      rest = &list[end_of_list(list)..];
    } else {
      plain.push('<');
      rest = &list[1..];
    }
  }

  plain + rest
}

/// The position after the bracket that closes the first one. The arrow in
/// `fn() -> u8` is no bracket.
fn end_of_list(text: &str) -> usize {
  let mut depth = 0;
  let mut before = ' ';

  for (at, it) in text.char_indices() {
    match it {
      '<' => depth += 1,
      '>' if before != '-' => depth -= 1,
      _ => {}
    }

    if depth == 0 {
      return at + 1;
    }

    before = it;
  }

  text.len()
}

fn is_name(it: char) -> bool {
  it.is_alphanumeric() || it == '_'
}

#[cfg(test)]
#[path = "tests/path.rs"]
mod tests;
