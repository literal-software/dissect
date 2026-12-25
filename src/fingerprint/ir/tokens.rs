//! Splits a line of IR into the parts that matter for a fingerprint.

/// A part of a line.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Token<'a> {
  /// Text that is part of the code.
  Text(&'a [u8]),
  /// A reference to a global: the name after `@`, without its quotes.
  Global(&'a str),
  /// The source line of the code before it. The separator before it belongs
  /// to it too: `ret void, !dbg !7` is the same code as `ret void`.
  DebugLocation,
}

/// How a reference to a source line starts. Its number follows.
const DEBUG_LOCATION: &[u8] = b"!dbg !";

/// Splits a line. It leaves out comments, metadata and attribute groups,
/// because their numbers move when unrelated code changes.
pub(super) fn tokens(line: &str) -> Tokens<'_> {
  Tokens { line, at: 0 }
}

/// The iterator that [`tokens`] returns.
pub(super) struct Tokens<'a> {
  line: &'a str,
  at: usize,
}

impl<'a> Iterator for Tokens<'a> {
  type Item = Token<'a>;

  fn next(&mut self) -> Option<Token<'a>> {
    let bytes = self.line.as_bytes();

    loop {
      match *bytes.get(self.at)? {
        b';' => return None,
        b'!' if bytes[self.at..].starts_with(DEBUG_LOCATION) => {
          let number = self.at + DEBUG_LOCATION.len();
          self.at = number + word_length(&bytes[number..]);
          return Some(Token::DebugLocation);
        }
        b'!' => self.at += 1 + word_length(&bytes[self.at + 1..]),
        b'#' if starts_with_digit(&bytes[self.at + 1..]) => {
          self.at += 1 + word_length(&bytes[self.at + 1..]);
        }
        b'@' => return Some(Token::Global(self.global_name())),
        _ => return Some(Token::Text(self.text())),
      }
    }
  }
}

impl<'a> Tokens<'a> {
  /// Reads the name after an `@`.
  fn global_name(&mut self) -> &'a str {
    let (name, length) = name_at_start(&self.line[self.at + 1..]);
    self.at += 1 + length;
    name
  }

  /// Reads text up to the next special character outside a string.
  fn text(&mut self) -> &'a [u8] {
    let bytes = &self.line.as_bytes()[self.at..];
    let mut length = 0;

    while let Some(byte) = bytes.get(length) {
      let special = matches!(byte, b';' | b'!' | b'@' | b'#');

      if special && length > 0 {
        break;
      }

      length += match byte {
        b'"' => quoted_length(&bytes[length..]),
        _ => 1,
      };
    }

    self.at += length;
    &bytes[..length]
  }
}

/// Reads a global name at the start of the text. Returns the name without
/// its quotes, and the number of bytes that it takes.
pub(super) fn name_at_start(text: &str) -> (&str, usize) {
  if text.starts_with('"') {
    let length = quoted_length(text.as_bytes());
    return (text[1..length].trim_end_matches('"'), length);
  }

  let length = word_length(text.as_bytes());
  (&text[..length], length)
}

/// The length of a string with its quotes. IR writes a quote inside a string
/// as `\22`, so the next quote always ends it.
fn quoted_length(bytes: &[u8]) -> usize {
  let inner = bytes[1..].iter().position(|byte| *byte == b'"');
  inner.map_or(bytes.len(), |inner| inner + 2)
}

/// The words that say how a linker sees an item. They depend on the codegen
/// units: an item that only its own unit uses is `internal`.
const LINKAGE: [&str; 15] = [
  "private",
  "internal",
  "available_externally",
  "linkonce",
  "linkonce_odr",
  "weak",
  "weak_odr",
  "common",
  "appending",
  "external",
  "dso_local",
  "dso_preemptable",
  "default",
  "hidden",
  "protected",
];

/// Removes the linkage from the start of a definition.
pub(super) fn without_linkage(definition: &str) -> &str {
  let mut rest = definition;

  while let Some((word, after)) = rest.split_once(' ') {
    if !LINKAGE.contains(&word) {
      break;
    }

    rest = after;
  }

  rest
}

fn word_length(bytes: &[u8]) -> usize {
  let is_word = |byte: &&u8| {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'$' | b'-')
  };

  bytes.iter().take_while(is_word).count()
}

fn starts_with_digit(bytes: &[u8]) -> bool {
  bytes.first().is_some_and(u8::is_ascii_digit)
}

#[cfg(test)]
#[path = "tests/tokens.rs"]
mod tests;
