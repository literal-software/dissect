//! Names of compiled items in the v0 mangling scheme.

use std::borrow::Cow;

/// Removes the crate disambiguators from a mangled name.
///
/// Cargo derives a disambiguator from the lockfile and the profile, so the
/// raw name of an unchanged function can differ between two builds.
pub(super) fn normalize(symbol: &str) -> Cow<'_, str> {
  let mut parts = crate_markers(symbol).peekable();

  if parts.peek().is_none() {
    return Cow::Borrowed(symbol);
  }

  let mut plain = String::with_capacity(symbol.len());
  let mut copied = 0;

  for (start, end) in parts {
    plain.push_str(&symbol[copied..start]);
    copied = end;
  }

  plain.push_str(&symbol[copied..]);
  Cow::Owned(plain)
}

/// The readable path of a mangled name.
pub(super) fn readable(symbol: &str) -> String {
  format!("{:#}", rustc_demangle::demangle(symbol))
}

/// The first name of each path in a mangled name. Among them are the crates
/// that can hold the code: a method of a trait has its type and the trait.
pub(super) fn roots(symbol: &str) -> Vec<String> {
  let readable = readable(symbol);
  let is_name = |it: char| it.is_alphanumeric() || it == '_';
  let mut roots = Vec::new();
  let mut rest = readable.as_str();

  while let Some(start) = rest.find(is_name) {
    let is_inside = rest[..start].ends_with("::");
    let name = &rest[start..];
    let end = name.find(|it| !is_name(it)).unwrap_or(name.len());
    rest = &name[end..];

    if !is_inside && rest.starts_with("::") {
      roots.push(name[..end].to_owned());
    }
  }

  roots
}

/// The crate that defines the item: the first crate in its path.
pub(super) fn home_crate(symbol: &str) -> Option<&str> {
  let (_, end) = crate_markers(symbol).next()?;
  let rest = &symbol[end..];
  let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
  let length: usize = rest[..digits].parse().ok()?;

  // An underscore separates the length from a name that starts with a digit
  // or an underscore.
  let name = rest[digits..].strip_prefix('_').unwrap_or(&rest[digits..]);
  name.get(..length)
}

/// Whether the name belongs to a Rust item.
pub(super) fn is_mangled(symbol: &str) -> bool {
  symbol.starts_with("_R") || symbol.starts_with("_ZN")
}

/// The byte ranges of the disambiguators: `s<base 62>_` after a `C` and
/// before the length of the crate name.
///
/// The search goes on after each range, because a disambiguator can contain
/// the text `Cs` itself.
fn crate_markers(symbol: &str) -> impl Iterator<Item = (usize, usize)> {
  let mut from = if symbol.starts_with("_R") {
    0
  } else {
    symbol.len()
  };

  std::iter::from_fn(move || {
    while let Some(at) = symbol[from..].find("Cs") {
      let start = from + at + 1;
      from = start;

      if let Some(end) = marker_end(symbol.as_bytes(), start) {
        from = end;
        return Some((start, end));
      }
    }

    None
  })
}

/// The end of the disambiguator that starts here, if one does.
fn marker_end(symbol: &[u8], start: usize) -> Option<usize> {
  let digits = symbol[start + 1..]
    .iter()
    .take_while(|byte| byte.is_ascii_alphanumeric())
    .count();
  let end = start + 1 + digits;

  let closed = symbol.get(end) == Some(&b'_');
  let named = symbol.get(end + 1).is_some_and(u8::is_ascii_digit);
  (closed && named).then_some(end + 1)
}

#[cfg(test)]
#[path = "tests/symbol.rs"]
mod tests;
