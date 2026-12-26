//! The functions without code, because nothing in the crate calls them.
//!
//! rustc writes no code for a private, a generic or an `#[inline]` function
//! that nothing calls. The coverage map still has a region of it, so that a
//! coverage report can show it. The map names the function by its hash, and
//! the list of names is compressed.

use std::collections::HashMap;
use std::io::Read;

use flate2::read::ZlibDecoder;

use crate::fingerprint::index::reference_of;
use crate::fingerprint::{Definition, Digest, Role, SourceLine};

const RECORD: &str = "@__covrec_";
const NAMES: &str = "@__llvm_prf_nm =";
const FILES: &str = "@__llvm_coverage_mapping =";

/// What stands between two names in the list.
const SEPARATOR: char = '\u{1}';

/// The coverage map of one module.
#[derive(Default)]
pub(super) struct CoverageMap {
  /// The regions of the functions without code, by the hash of the name.
  records: Vec<(u64, Vec<u8>)>,
  names: Vec<u8>,
  files: Vec<u8>,
}

impl CoverageMap {
  /// Adds a line that defines a global. Those that belong to no map are
  /// ignored.
  pub fn add(&mut self, line: &str) {
    if line.starts_with(RECORD) {
      self.records.extend(record_without_code(line));
    } else if line.starts_with(NAMES) {
      self.names = string(line).unwrap_or_default();
    } else if line.starts_with(FILES) {
      self.files = string(line).unwrap_or_default();
    }
  }

  /// The functions without code. A map in a form of another compiler gives
  /// none.
  pub fn definitions(&self) -> Vec<Definition> {
    if self.records.is_empty() {
      return Vec::new();
    }

    let names = names(&self.names).unwrap_or_default();
    let names: HashMap<_, _> = names
      .split(SEPARATOR)
      .map(|name| (reference_of(name), name))
      .collect();
    let files = files(&self.files).unwrap_or_default();

    self
      .records
      .iter()
      .filter_map(|(name, map)| {
        let symbol = *names.get(name)?;
        Some(Definition {
          symbol: symbol.to_owned(),
          digest: Digest::of(""),
          references: Vec::new(),
          role: Role::Uncalled,
          source: Some(start(map, &files)?),
        })
      })
      .collect()
  }
}

/// Reads `<{ i64 name, i32 length, i64 code, i64 files, [.. x i8] c"map" }>`.
/// The hash of the code is 0 when there is none.
fn record_without_code(line: &str) -> Option<(u64, Vec<u8>)> {
  let (_, values) = line.split_once("}> <{ i64 ")?;
  let mut values = values.split(", ");
  let name: i64 = values.next()?.parse().ok()?;
  let code = values.nth(1)?;
  (code == "i64 0").then_some((name.cast_unsigned(), string(line)?))
}

/// The bytes of the string in a line. IR writes a special character as `\`
/// and two digits, and a `\` as two of them.
fn string(line: &str) -> Option<Vec<u8>> {
  let (_, text) = line.split_once(" c\"")?;
  let (text, _) = text.split_once('"')?;
  let mut bytes = Vec::with_capacity(text.len());
  let mut rest = text.as_bytes();

  while let Some((first, after)) = rest.split_first() {
    let (byte, length) = match (first, after.first()) {
      (b'\\', Some(b'\\')) => (b'\\', 1),
      (b'\\', _) => {
        let digits = std::str::from_utf8(after.get(..2)?).ok()?;
        (u8::from_str_radix(digits, 16).ok()?, 2)
      }
      _ => (*first, 0),
    };
    bytes.push(byte);
    rest = &after[length..];
  }

  Some(bytes)
}

/// The names are one text, after its length and its compressed length.
fn names(mut bytes: &[u8]) -> Option<String> {
  String::from_utf8(unpacked(&mut bytes)?).ok()
}

/// The files, after their number and the two lengths. The first one is the
/// folder in which the compiler ran, and the paths become relative to it.
fn files(mut bytes: &[u8]) -> Option<Vec<String>> {
  number(&mut bytes)?;
  let unpacked = unpacked(&mut bytes)?;
  let mut rest = unpacked.as_slice();
  let mut files = Vec::new();

  while !rest.is_empty() {
    let length = number(&mut rest)?;
    let (file, after) = rest.split_at_checked(length)?;
    files.push(String::from_utf8(file.to_vec()).ok()?);
    rest = after;
  }

  let folder = files.first()?.clone();
  let inside = |file: String| {
    let path = file
      .strip_prefix(&folder)
      .map(|it| it.trim_start_matches(SLASH));
    path.map(str::to_owned).unwrap_or(file)
  };
  Some(files.into_iter().map(inside).collect())
}

const SLASH: [char; 2] = ['/', '\\'];

/// The text after its length and its compressed length, which is 0 for a text
/// that is not compressed.
fn unpacked(bytes: &mut &[u8]) -> Option<Vec<u8>> {
  let length = number(bytes)?;
  let compressed = number(bytes)?;

  if compressed == 0 {
    return Some(bytes.get(..length)?.to_vec());
  }

  let mut text = Vec::new();
  let mut decoder = ZlibDecoder::new(bytes.get(..compressed)?);
  decoder.read_to_end(&mut text).ok()?;
  Some(text)
}

/// Where the first region starts. Before it are the list of files, the list of
/// expressions and the number of regions, and each region starts with its
/// counter.
fn start(mut map: &[u8], files: &[String]) -> Option<SourceLine> {
  let numbers = &mut map;
  let file_count = number(numbers)?;
  let file = number(numbers)?;

  for _ in 1..file_count {
    number(numbers)?;
  }

  let expressions = number(numbers)?;

  for _ in 0..expressions * 2 {
    number(numbers)?;
  }

  let _regions = number(numbers)?;
  let _counter = number(numbers)?;

  Some(SourceLine {
    file: files.get(file)?.clone(),
    line: u32::try_from(number(numbers)?).ok()?,
  })
}

/// Reads a number in LEB128: seven bits in each byte, the lowest first.
fn number(bytes: &mut &[u8]) -> Option<usize> {
  let mut value = 0_usize;

  for position in 0_u32.. {
    let (byte, rest) = bytes.split_first()?;
    let bits = usize::from(byte & 0x7f);
    *bytes = rest;
    value |= bits.checked_shl(position * 7)?;

    if byte & 0x80 == 0 {
      break;
    }
  }

  Some(value)
}

#[cfg(test)]
#[path = "tests/uncalled.rs"]
mod tests;
