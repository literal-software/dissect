//! Builds the tests and joins the summaries of all crates.

mod cargo;
mod native;
mod program;
mod setup;

use std::collections::HashSet;

use anyhow::Result;

pub(crate) use program::Program;
pub(crate) use setup::instrument;

use super::summaries;
use crate::fingerprint::Index;
use crate::project::{BuildOptions, Dependencies, Environment, Workspace};
use cargo::compile;
use setup::prepare;

/// The test programs of the workspace and the functions in them.
pub(crate) struct Build {
  /// The test programs.
  pub programs: Vec<Program>,
  /// The compiled functions.
  pub index: Index,
  /// The source files of the workspace crates.
  pub sources: HashSet<String>,
}

/// Compiles the tests without running them.
///
/// # Errors
///
/// Returns an error when the build fails.
pub(crate) fn build(
  workspace: &Workspace,
  environment: &Environment,
  dependencies: &Dependencies,
  options: &BuildOptions,
) -> Result<Build> {
  prepare(workspace, environment, dependencies)?;

  let output = compile(workspace, options)?;
  let mut summaries = summaries::read_all(&workspace.summary_folder())?;

  // The index needs only the definitions.
  let sources = summaries
    .iter_mut()
    .flat_map(|it| it.sources.drain(..))
    .collect();
  summaries.push(output.native_code);

  Ok(Build {
    programs: output.programs,
    index: Index::new(summaries, dependencies),
    sources,
  })
}
