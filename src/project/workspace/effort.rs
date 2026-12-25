//! Estimates how long the compiler works on a test program.
//!
//! The estimate must be the same on each machine, so it uses only the source
//! files. It counts whole steps of a size: a small change of a file must not
//! move a program to another machine.

use std::ffi::OsStr;
use std::path::Path;

use cargo_metadata::{Target, TargetKind};
use ignore::WalkBuilder;

/// The source of a test program that takes as long to compile as its other
/// work, in bytes.
const TEST_STEP: u64 = 100_000;

/// The same for the unit tests of a library. In two measured workspaces, a
/// library compiled about eight times faster for its size.
const LIBRARY_STEP: u64 = 800_000;

/// The estimate for the test program of a target.
pub(super) fn effort(target: &Target) -> u64 {
  let file = target.src_path.as_std_path();

  1 + match target.kind.first() {
    // Most of the code is in the library.
    Some(TargetKind::Bin | TargetKind::Example) => 0,
    Some(TargetKind::Test | TargetKind::Bench) => source(file) / TEST_STEP,
    _ => source(file) / LIBRARY_STEP,
  }
}

/// The size of a source file and of the folder with its modules.
fn source(file: &Path) -> u64 {
  let is_root = ["main.rs", "lib.rs"].iter().any(|it| file.ends_with(it));

  match file.parent() {
    Some(folder) if is_root => size(folder),
    _ => size(file) + size(&file.with_extension("")),
  }
}

/// The size of all Rust files in a folder, or of one file.
fn size(path: &Path) -> u64 {
  let mut files = WalkBuilder::new(path);
  files.standard_filters(false);

  files
    .build()
    .flatten()
    .filter(|it| it.path().extension() == Some(OsStr::new("rs")))
    .filter_map(|it| it.metadata().ok())
    .filter(std::fs::Metadata::is_file)
    .map(|it| it.len())
    .sum()
}

#[cfg(test)]
#[path = "tests/effort.rs"]
mod tests;
