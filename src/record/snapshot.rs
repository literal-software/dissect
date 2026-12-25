//! The state that a result belongs to.

use std::collections::HashSet;

use crate::fingerprint::{Digest, Index};
use crate::project::{Environment, Files, Named, Readable, Settings};

/// The state of the project that a run belongs to.
#[derive(Clone, Copy)]
pub(crate) struct Snapshot<'a> {
  /// The compiler and the build settings.
  pub environment: &'a Environment,
  /// The compiled functions.
  pub index: &'a Index,
  /// How long the compiler worked on the test programs, in milliseconds.
  pub compile_millis: u64,
  /// The files of the project.
  pub files: &'a Files,
  /// The packages from outside the workspace.
  pub dependencies: Digest,
  /// The files that the compiler read for this build.
  pub compiled: &'a HashSet<String>,
  /// The source files of the workspace crates.
  pub sources: &'a HashSet<String>,
  /// The paths that the source files name.
  pub named: &'a Named,
  /// The settings of the project.
  pub settings: &'a Settings,
}

impl Snapshot<'_> {
  /// The files that each test can read while it runs.
  pub fn readable(&self) -> Readable<'_> {
    Readable::new(self.files, self.settings, self.sources, self.named)
  }
}
