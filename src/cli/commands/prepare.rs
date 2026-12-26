//! `cargo dissect machines`, `libraries` and `compile`.

use std::fs;
use std::process::ExitCode;

use anyhow::Result;
use serde::Serialize;

use crate::cli::arguments::{
  CompileOptions, LibrariesOptions, MachinesOptions,
};
use crate::cli::state::Project;
use crate::compile::restore_library_times;
use crate::forecast::{Forecast, count_tests};
use crate::plan::{Machine, Size, machines};
use crate::project::Shard;
use crate::report::count;
use crate::timings::{Phase, time};

/// The result for scripts and CI systems.
#[derive(Serialize)]
struct Document {
  /// The estimated number of affected tests.
  tests: usize,
  machines: Vec<Machine>,
  /// The name of the build of all that the test programs share.
  libraries: String,
}

/// Compiles all that the test programs share.
pub(in crate::cli) fn libraries(
  options: &LibrariesOptions,
) -> Result<ExitCode> {
  Project::open(&options.common)?.compile_libraries()?;
  println!("Compiled the libraries");
  Ok(ExitCode::SUCCESS)
}

/// Compiles the test programs of several shards. Cargo then works on all of
/// them at the same time, and the run of each shard finds them. It reuses the
/// libraries that another machine compiled.
pub(in crate::cli) fn compile(options: &CompileOptions) -> Result<ExitCode> {
  let mut project = Project::open(&options.common)?;
  let build = &options.common.build;
  project.workspace.take_all(&options.shards, build)?;
  restore_library_times(&project.workspace)?;
  project.compile()?;
  Ok(ExitCode::SUCCESS)
}

/// Chooses the machines for a run. It compiles nothing.
pub(in crate::cli) fn choose_machines(
  options: &MachinesOptions,
) -> Result<ExitCode> {
  let mut project = Project::open(&options.common)?;
  let groups = project.workspace.group_count(&options.common.build)?;
  let total = options.max_machines.clamp(1, groups.max(1));
  let mut shards = Vec::new();
  let mut unknown = Vec::new();

  for shard in Shard::all(total) {
    project.take(shard)?;

    if project.record.is_empty() {
      unknown.push(shard);
    } else if options.all {
      shards.push((shard, Forecast::everything(&project.record)));
    } else if project.is_settled() {
      // No machine writes the record of this shard.
      project.keep_record()?;
    } else {
      shards.push((shard, project.forecast()?));
    }
  }

  // A shard without a record gets an equal share of all tests.
  if !unknown.is_empty() {
    println!(
      "{} of {total} without a record",
      count(unknown.len(), "shard")
    );
    let tests = time(Phase::Estimate, || known_tests(&project));
    let share = Forecast::unknown(tests.div_ceil(total));
    shards.extend(unknown.into_iter().map(|shard| (shard, share)));
  }

  let tests = shards.iter().map(|(_, it)| it.tests).sum();
  let size = Size {
    tests: options.tests_per_machine,
    machines: options.max_machines,
  };
  let document = Document {
    tests,
    machines: machines(shards, size),
    libraries: project.libraries_name(),
  };

  report(&document);

  if let Some(path) = &options.out {
    fs::write(path, serde_json::to_string_pretty(&document)? + "\n")?;
  }

  Ok(ExitCode::SUCCESS)
}

/// The number of tests in the source files that are known without a build.
fn known_tests(project: &Project) -> usize {
  let sources = project.known_sources();
  let files = sources.iter().map(String::as_str);
  count_tests(&project.workspace.root, files)
}

fn report(document: &Document) {
  if document.machines.is_empty() {
    println!("Nothing changed");
    return;
  }

  let tests = count(document.tests, "test");
  let machines = count(document.machines.len(), "machine");
  println!("About {tests} on {machines}");

  for machine in &document.machines {
    println!("  {}: shards {}", machine.number, machine.shards);
  }
}
