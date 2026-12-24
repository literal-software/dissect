//! The string literals of a Rust source file.

/// The content of each literal, as it is written. Comments have none.
pub(super) fn literals(text: &str) -> Vec<&str> {
  let mut found = Vec::new();
  let mut rest = text;
  let mut in_word = false;

  while let Some(first) = rest.chars().next() {
    let (length, literal) = token(rest, first, in_word);
    found.extend(literal);

    in_word = length == first.len_utf8() && is_word(first);
    rest = &rest[length..];
  }

  found
}

/// The length of the next token, and its content if it is a string.
fn token(rest: &str, first: char, in_word: bool) -> (usize, Option<&str>) {
  match first {
    '/' if rest.starts_with("//") => (line(rest), None),
    '/' if rest.starts_with("/*") => (comment(rest), None),
    '\'' => (character(rest), None),
    '"' => string(rest),
    'r' | 'b' | 'c' if !in_word => {
      raw_string(rest).unwrap_or((first.len_utf8(), None))
    }
    _ => (first.len_utf8(), None),
  }
}

fn line(rest: &str) -> usize {
  rest.find('\n').unwrap_or(rest.len())
}

/// A block comment can hold others.
fn comment(rest: &str) -> usize {
  let mut depth = 0;
  let mut at = 0;

  while let Some(found) = rest[at..].find(['/', '*']) {
    at += found;

    if rest[at..].starts_with("/*") {
      depth += 1;
      at += 2;
    } else if rest[at..].starts_with("*/") {
      depth -= 1;
      at += 2;
    } else {
      at += 1;
    }

    if depth == 0 {
      return at;
    }
  }

  rest.len()
}

/// A quote starts a character, such as `'"'`, or a lifetime, such as `'a`.
fn character(rest: &str) -> usize {
  let mut characters = rest.char_indices().skip(1);
  let first = characters.next().map(|it| it.1);

  if first == Some('\\') {
    // The character after the backslash can be a quote.
    let end = rest.get(3..).and_then(|it| it.find('\''));
    return end.map_or(rest.len(), |end| end + 4);
  }

  match characters.next() {
    Some((at, '\'')) => at + 1,
    _ => 1,
  }
}

fn string(rest: &str) -> (usize, Option<&str>) {
  let mut is_escaped = false;

  for (at, character) in rest.char_indices().skip(1) {
    if character == '"' && !is_escaped {
      return (at + 1, Some(&rest[1..at]));
    }

    is_escaped = character == '\\' && !is_escaped;
  }

  (rest.len(), None)
}

/// A string such as `r#"text"#`. `None` means that the text starts with
/// something else, such as a name.
fn raw_string(rest: &str) -> Option<(usize, Option<&str>)> {
  let start = rest.trim_start_matches(['b', 'c']).strip_prefix('r')?;
  let content = start.trim_start_matches('#');
  let hashes = &start[..start.len() - content.len()];
  let content = content.strip_prefix('"')?;

  let end = format!("\"{hashes}");
  let length = content.find(&end)?;
  let before = rest.len() - content.len();
  Some((before + length + end.len(), Some(&content[..length])))
}

fn is_word(character: char) -> bool {
  character.is_alphanumeric() || character == '_'
}

#[cfg(test)]
#[path = "tests/literals.rs"]
mod tests;
