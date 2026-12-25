//! Decides what the worker does with a test program.

use std::env;
use std::ffi::OsString;
use std::path::Path;

use crate::execute::session::Task;
use crate::record::TestId;

/// What to do with a program.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Purpose {
  /// Run it and record this test.
  Record(TestId),
  /// Run it without a record.
  Forward,
  /// Do not run the program with this name.
  Skip(String),
}

/// The purpose of a program in this session.
pub(super) fn purpose(
  task: &Task,
  program: &Path,
  arguments: &[OsString],
) -> Purpose {
  match task {
    Task::List => Purpose::Forward,
    Task::EachTest => {
      single_test(arguments).map_or(Purpose::Forward, Purpose::Record)
    }
    Task::WholePrograms(programs) => match programs.get(program) {
      Some(known) if known.selected => {
        Purpose::Record(TestId::whole(&known.id, known.with_ignored))
      }
      Some(known) => Purpose::Skip(known.id.clone()),
      None => Purpose::Forward,
    },
  }
}

/// The test that nextest asks for: `<program> --exact <name>`.
fn single_test(arguments: &[OsString]) -> Option<TestId> {
  let program = env::var("NEXTEST_BINARY_ID").ok()?;
  let name = exact_name(arguments)?;
  Some(TestId { program, name })
}

fn exact_name(arguments: &[OsString]) -> Option<String> {
  let texts: Vec<_> = arguments.iter().map(|it| it.to_string_lossy()).collect();

  if !texts.iter().any(|text| text == "--exact") {
    return None;
  }

  let name = texts.iter().find(|text| !text.starts_with("--"))?;
  Some(name.clone().into_owned())
}

#[cfg(test)]
#[path = "tests/purpose.rs"]
mod tests;
