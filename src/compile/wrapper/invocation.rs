//! The parts of a rustc command line that matter here.

use std::ffi::OsString;
use std::path::PathBuf;

/// A call of rustc by Cargo.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Invocation {
  crate_name: String,
  extra_filename: String,
  out_dir: PathBuf,
  is_proc_macro: bool,
  links: bool,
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

  /// A file name that differs for each crate of the build.
  pub fn unique_name(&self) -> String {
    let place = self.out_dir.to_string_lossy();
    let digest = crate::fingerprint::Digest::of(place.as_bytes());
    format!("{}{}-{digest}", self.crate_name, self.extra_filename)
  }

  /// The file in which rustc lists the sources of the crate.
  pub fn dependency_file(&self) -> PathBuf {
    let name = format!("{}{}.d", self.crate_name, self.extra_filename);
    self.out_dir.join(name)
  }

  /// Takes one option. `None` means that the call only asks for information.
  fn set(&mut self, flag: &str, value: String) -> Option<()> {
    match flag {
      "--crate-name" => self.crate_name = value,
      "--crate-type" => self.is_proc_macro |= value == "proc-macro",
      "--emit" => self.links |= value.split(',').any(|kind| kind == "link"),
      "--out-dir" => self.out_dir = value.into(),
      "-C" => {
        if let Some(name) = value.strip_prefix("extra-filename=") {
          name.clone_into(&mut self.extra_filename);
        }
      }
      _ => return None,
    }

    Some(())
  }
}

#[cfg(test)]
#[path = "tests/invocation.rs"]
mod tests;
