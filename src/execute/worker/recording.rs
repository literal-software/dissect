//! Runs one test and writes its trace.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};
use std::time::Instant;

use anyhow::Result;

use super::{PROFILE_FILE, status_of};
use crate::process::exit_code;
use crate::profile::executed;
use crate::record::{TestId, Trace};

/// The name of the profile of one process. The number of the process and
/// the mark of its program keep apart the programs that the test starts. `%c`
/// asks for the continuous mode: the counters are in the file while the
/// process runs, so a program that the test stops with a signal keeps them.
const PROFILE_NAME: &str = "%p-%m%c.profraw";

/// Runs a test with a profile folder of its own.
pub(super) fn record(
  mut command: Command,
  test: TestId,
  session: &Path,
) -> Result<ExitCode> {
  let folder = tempfile::tempdir()?;
  command.env(PROFILE_FILE, folder.path().join(PROFILE_NAME));

  let start = Instant::now();
  let status = status_of(&mut command)?;
  let millis = u32::try_from(start.elapsed().as_millis()).unwrap_or(u32::MAX);

  let functions = functions(folder.path()).unwrap_or_else(|error| {
    eprintln!("cargo-dissect: {test} has no record: {error:#}");
    None
  });

  // A test without a recording counts as failed, so it runs again.
  Trace {
    test,
    passed: status.success() && functions.is_some(),
    millis,
    functions: functions.unwrap_or_default().into_iter().collect(),
  }
  .write_into(session)?;

  Ok(exit_code(status))
}

/// The functions that the test ran, in all of its processes. A test that
/// ended without its exit handlers has no recording.
fn functions(folder: &Path) -> Result<Option<BTreeSet<u64>>> {
  let mut found = None;

  for entry in fs::read_dir(folder)? {
    let mut functions = executed(&fs::read(entry?.path())?)?;
    found
      .get_or_insert_with(BTreeSet::new)
      .append(&mut functions);
  }

  Ok(found)
}
