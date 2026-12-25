//! The parts of a rustc command line that matter here.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::compile::unit;

/// A call of rustc by Cargo.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Invocation {
  crate_name: String,
  extra_filename: String,
  out_dir: PathBuf,
  is_proc_macro: bool,
  is_program: bool,
  has_crate_type: bool,
  links: bool,
  is_optimized: bool,
  has_debug_information: bool,
}

impl Invocation {
  /// Reads the arguments. A call that compiles no crate, such as
  /// `rustc -vV`, gives `None`.
  pub fn parse(arguments: &[OsString]) -> Option<Self> {
    let mut invocation = Self::default();
    let mut rest = arguments.iter().map(|it| it.to_string_lossy());

    while let Some(argument) = rest.next() {
      let (flag, value) = match argument.split_once('=') {
        Some((flag, value)) if flag.starts_with("--") => {
          (flag.to_owned(), Some(value.to_owned()))
        }
        _ => (argument.into_owned(), None),
      };

      match flag.as_str() {
        "--crate-name" | "--crate-type" | "--emit" | "--out-dir" | "-C"
        | "--print" => {
          let value = value.or_else(|| rest.next().map(Into::into))?;
          invocation.set(&flag, value)?;
        }
        _ => {}
      }
    }

    (!invocation.crate_name.is_empty()).then_some(invocation)
  }

  /// Whether the call makes a program or a library that a test can run.
  pub fn makes_test_code(&self) -> bool {
    let is_build_script = self.crate_name.starts_with("build_script_");
    self.links && !self.is_proc_macro && !is_build_script
  }

  /// Whether the call makes a test program. Cargo gives it no type.
  pub fn is_test_program(&self) -> bool {
    self.links && !self.has_crate_type
  }

  /// Whether LLVM optimizes the code.
  pub fn is_optimized(&self) -> bool {
    self.is_optimized
  }

  /// Whether the profile asks for debug information.
  pub fn has_debug_information(&self) -> bool {
    self.has_debug_information
  }

  /// The folder in which rustc writes.
  pub fn out_dir(&self) -> &Path {
    &self.out_dir
  }

  /// The name of each written file, without its extension.
  pub fn file_stem(&self) -> String {
    format!("{}{}", self.crate_name, self.extra_filename)
  }

  /// A file name that differs for each crate of the build.
  pub fn unique_name(&self) -> String {
    let place = self.out_dir.to_string_lossy();
    let digest = crate::fingerprint::Digest::of(place.as_bytes());
    format!("{}-{digest}", self.file_stem())
  }

  /// The name of the unit in this package.
  pub fn unit(&self, package: &str) -> String {
    if self.has_crate_type {
      unit::crate_of(package, &self.crate_name, self.is_program)
    } else {
      unit::test(&self.extra_filename)
    }
  }

  /// The file in which rustc lists the sources of the crate.
  pub fn dependency_file(&self) -> PathBuf {
    self.out_dir.join(format!("{}.d", self.file_stem()))
  }

  /// Takes one option. `None` means that the call only asks for information.
  fn set(&mut self, flag: &str, value: String) -> Option<()> {
    match flag {
      "--crate-name" => self.crate_name = value,
      "--crate-type" => {
        self.has_crate_type = true;
        self.is_proc_macro |= value == "proc-macro";
        self.is_program |= value == "bin";
      }
      "--emit" => self.links |= value.split(',').any(|kind| kind == "link"),
      "--out-dir" => self.out_dir = value.into(),
      "-C" => self.set_codegen(&value),
      _ => return None,
    }

    Some(())
  }

  fn set_codegen(&mut self, option: &str) {
    match option.split_once('=') {
      Some(("extra-filename", name)) => {
        name.clone_into(&mut self.extra_filename);
      }
      Some(("opt-level", level)) => self.is_optimized = level != "0",
      Some(("debuginfo", level)) => {
        self.has_debug_information = !matches!(level, "0" | "none");
      }
      _ => {}
    }
  }
}

#[cfg(test)]
#[path = "tests/invocation.rs"]
mod tests;
