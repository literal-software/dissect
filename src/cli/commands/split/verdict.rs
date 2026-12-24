//! The result of all parts together.

use std::collections::BTreeSet;
use std::process::ExitCode;

use crate::plan::Bundle;
use crate::record::{TestId, Trace};
use crate::report::count;

/// How the run ended on all machines together.
pub(super) struct Verdict {
  passed: usize,
  failed: Vec<TestId>,
  /// The selected tests without a result. Their machine stopped early.
  missing: Vec<TestId>,
}

impl Verdict {
  /// Compares the results with the plan.
  pub fn of(bundle: &Bundle, traces: &[Trace]) -> Self {
    let failed = traces.iter().filter(|trace| !trace.passed);
    let ended: BTreeSet<_> = traces.iter().map(|trace| &trace.test).collect();
    let selected = bundle.chunks.iter().flat_map(|chunk| &chunk.tests);

    Self {
      passed: traces.iter().filter(|trace| trace.passed).count(),
      failed: failed.map(|trace| trace.test.clone()).collect(),
      missing: selected.filter(|it| !ended.contains(it)).cloned().collect(),
    }
  }

  /// Prints the number of passed tests and the names of the others.
  pub fn print(&self) {
    println!("{} passed", count(self.passed, "test"));

    for (tests, end) in [(&self.failed, "failed"), (&self.missing, "not run")] {
      for test in tests {
        println!("{end}: {test}");
      }
    }
  }

  /// Success when every selected test passed.
  pub fn exit_code(&self) -> ExitCode {
    let complete = self.failed.is_empty() && self.missing.is_empty();

    if complete {
      ExitCode::SUCCESS
    } else {
      ExitCode::FAILURE
    }
  }
}
