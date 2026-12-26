use std::io::Write;

use tempfile::NamedTempFile;

use super::*;

/// An ELF file with one section: the table of names, with these names.
fn elf(names: &[u8]) -> NamedTempFile {
  let mut header = [0; HEADER];
  header[..ELF.len()].copy_from_slice(&ELF);
  header[0x28] = 64;
  header[0x3a] = 64;
  header[0x3c] = 1;

  let mut section = [0; HEADER];
  section[0x18] = 128;
  section[0x20] = u8::try_from(names.len()).unwrap();

  file(&[&header[..], &section[..], names].concat())
}

fn file(content: &[u8]) -> NamedTempFile {
  let mut file = NamedTempFile::new().unwrap();
  file.write_all(content).unwrap();
  file
}

#[test]
fn a_program_with_the_section_has_counters() {
  let program = elf(b"\0.text\0__llvm_prf_cnts\0");
  assert!(has_counters(program.path()));
}

#[test]
fn a_program_without_the_section_has_none() {
  let program = elf(b"\0.text\0__llvm_prf_data\0");
  assert!(!has_counters(program.path()));
}

#[test]
fn a_program_of_another_format_has_counters() {
  let program = file(&[0xcf, 0xfa, 0xed, 0xfe, 0, 0, 0, 0]);
  assert!(has_counters(program.path()));
}

#[test]
fn a_program_that_cannot_be_read_has_counters() {
  assert!(has_counters(Path::new("no/such/program")));

  let cut = file(&ELF);
  assert!(has_counters(cut.path()));
}
