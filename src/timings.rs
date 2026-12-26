//! The time of each phase of a command, for the option `--timings`.
//!
//! One recorder serves the whole process, because the phases are in many
//! modules. It is off until [`start`] is called.

use std::fmt::Write;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

static RECORDER: Mutex<Option<Timings>> = Mutex::new(None);

/// A part of a command that is timed. No phase contains another one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Phase {
  Workspace,
  Record,
  Environment,
  Dependencies,
  ProjectFiles,
  Changes,
  Estimate,
  SourceFiles,
  Build,
  Summaries,
  Index,
  List,
  NamedFiles,
  Selection,
  Pack,
  TestRun,
  WriteRecord,
  ReadPlan,
  WritePlan,
}

impl Phase {
  /// The name in the table. The table in `docs/how-it-works.md` has the same
  /// names.
  fn name(self) -> &'static str {
    match self {
      Self::Workspace => "read the workspace",
      Self::Record => "read the record",
      Self::Environment => "read the environment",
      Self::Dependencies => "read the dependencies",
      Self::ProjectFiles => "read the project files",
      Self::Changes => "look for a change",
      Self::Estimate => "estimate the tests",
      Self::SourceFiles => "read the source files",
      Self::Build => "build with Cargo",
      Self::Summaries => "read the summaries",
      Self::Index => "make the index",
      Self::List => "list the tests",
      Self::NamedFiles => "find the named files",
      Self::Selection => "select the tests",
      Self::Pack => "pack the tests",
      Self::TestRun => "run the tests",
      Self::WriteRecord => "write the record",
      Self::ReadPlan => "read the plan",
      Self::WritePlan => "write the plan",
    }
  }
}

/// Turns the recorder on. The total time starts here.
pub(crate) fn start() {
  *recorder() = Some(Timings::new());
}

/// Does the work and records its time, also when its result is an error.
pub(crate) fn time<T>(phase: Phase, work: impl FnOnce() -> T) -> T {
  let start = Instant::now();
  let result = work();

  if let Some(timings) = recorder().as_mut() {
    timings.add(phase, start.elapsed());
  }

  result
}

/// Turns the recorder off and gives its table. There is none without
/// [`start`].
pub(crate) fn finish() -> Option<String> {
  let timings = recorder().take()?;
  Some(timings.table(timings.start.elapsed()))
}

fn recorder() -> MutexGuard<'static, Option<Timings>> {
  RECORDER.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The phases of one command, in the order in which they first ended.
struct Timings {
  start: Instant,
  phases: Vec<(Phase, Duration)>,
}

impl Timings {
  fn new() -> Self {
    Self {
      start: Instant::now(),
      phases: Vec::new(),
    }
  }

  /// Adds a time. A phase that runs again keeps one line with the sum.
  fn add(&mut self, phase: Phase, time: Duration) {
    match self.phases.iter_mut().find(|it| it.0 == phase) {
      Some((_, sum)) => *sum += time,
      None => self.phases.push((phase, time)),
    }
  }

  /// One line for each phase, one for the time outside them, and the total.
  fn table(&self, total: Duration) -> String {
    let timed: Duration = self.phases.iter().map(|it| it.1).sum();
    let phases = self.phases.iter().map(|it| (it.0.name(), it.1));
    let rest = [("other", total.saturating_sub(timed)), ("total", total)];
    let mut text = "Time of each phase:\n".to_owned();

    for (name, time) in phases.chain(rest) {
      let _ = writeln!(text, "  {name:<22} {:>9.3} s", time.as_secs_f64());
    }

    text
  }
}

#[cfg(test)]
#[path = "tests/timings.rs"]
mod tests;
