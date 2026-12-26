//! Finds out whether a program has counters.
//!
//! On Linux, a program without a counted function cannot use the continuous
//! mode of the profile runtime: the runtime prints an error and writes no
//! file. A test program without a test is such a program.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// The section with the counters in an ELF file.
const COUNTERS: &[u8] = b"__llvm_prf_cnts";

/// How an ELF file of 64 bits with the low byte first starts.
const ELF: [u8; 6] = [0x7f, b'E', b'L', b'F', 2, 1];

/// The size of the header, and of the part of a section header that is read.
const HEADER: usize = 64;

/// Whether the program has counters. Only an ELF file that can be read can
/// give `false`. A program of another format has them, as far as is known.
pub(super) fn has_counters(program: &Path) -> bool {
  let names = File::open(program).and_then(|mut file| section_names(&mut file));
  names.map_or(true, |names| names.is_none_or(|it| contains(&it, COUNTERS)))
}

/// The table with the names of all sections. `None` means another format.
fn section_names(file: &mut File) -> std::io::Result<Option<Vec<u8>>> {
  let mut header = [0; HEADER];

  if file.read(&mut header)? < HEADER || header[..ELF.len()] != ELF {
    return Ok(None);
  }

  let sections = number(&header[0x28..0x30]);
  let size = number(&header[0x3a..0x3c]);
  let names = number(&header[0x3e..0x40]);

  let mut section = [0; HEADER];
  file.seek(SeekFrom::Start(sections + names * size))?;
  file.read_exact(&mut section)?;

  let length = usize::try_from(number(&section[0x20..0x28])).unwrap_or(0);
  let mut table = vec![0; length];
  file.seek(SeekFrom::Start(number(&section[0x18..0x20])))?;
  file.read_exact(&mut table)?;
  Ok(Some(table))
}

/// A number with the low byte first.
fn number(bytes: &[u8]) -> u64 {
  let digits = bytes.iter().rev();
  digits.fold(0, |number, byte| (number << 8) | u64::from(*byte))
}

fn contains(table: &[u8], name: &[u8]) -> bool {
  table.windows(name.len()).any(|part| part == name)
}

#[cfg(test)]
#[path = "tests/counters.rs"]
mod tests;
