//! Builds the tests and joins the summaries of all crates.

mod cargo;
mod inputs;
mod libraries;
mod marks;
mod native;
mod program;
mod prune;
mod reuse;
mod setup;

use std::collections::HashSet;

use anyhow::Result;

pub(crate) use libraries::build_libraries;
pub(crate) use program::Program;
pub(crate) use prune::prune;
pub(crate) use reuse::{restore_library_times, restore_times};
pub(crate) use setup::instrument;

use super::{summaries, unit};
use crate::fingerprint::Index;
use crate::project::{
  BuildOptions, Dependencies, Environment, Workspace, add_declared,
};
use crate::timings::{Phase, time};
use cargo::{Units, compile};
use marks::Marks;
use reuse::remember;
use setup::prepare;

/// The test programs of the workspace and the functions in them.
pub(crate) struct Build {
  /// The test programs.
  pub programs: Vec<Program>,
  /// The compiled functions.
  pub index: Index,
  /// How long the compiler worked on the test programs, in milliseconds.
  pub millis: u64,
  /// The files that the compiler read for this build.
  pub compiled: HashSet<String>,
  /// The source files of the workspace crates, with the modules and the
  /// packages that this build leaves out.
  pub sources: HashSet<String>,
  /// The identities that Cargo gives the crates of this build.
  pub crates: HashSet<String>,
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

  let output = remember(workspace, &workspace.contents_file(), || {
    compile(workspace, options, Units::Tests)
  })?;
  let mut summaries = time(Phase::Summaries, || {
    summaries::read_all(&workspace.summary_folder())
  })?;

  // The folder also has the programs of other shards.
  summaries.retain(|it| output.units.contains(&it.unit));

  // The libraries do not count, because the shards share them.
  let programs = summaries.iter().filter(|it| unit::is_test(&it.unit));
  let millis = programs.map(|it| it.millis).sum();

  // The index needs only the definitions.
  let compiled: HashSet<_> = summaries
    .iter_mut()
    .flat_map(|it| it.sources.drain(..))
    .collect();

  // A package that this build leaves out has source files too.
  let mut sources = compiled.clone();
  sources.extend(workspace.targets());
  time(Phase::SourceFiles, || {
    add_declared(&mut sources, &workspace.root);
  });
  summaries.push(output.native_code);

  // Read the comments that exclude code.
  let marks = time(Phase::SourceFiles, || {
    Marks::read(&workspace.root, &sources)
  });
  let index = time(Phase::Index, || {
    let mut index = Index::new(summaries, dependencies);
    index.ignore(|source| marks.contain(source));
    index
  });

  Ok(Build {
    programs: output.programs,
    index,
    millis,
    compiled,
    sources,
    crates: output.crates,
  })
}
