//! The exit code that tells a script whether a test is selected.

use std::process::ExitCode;

/// At least one test is selected. An error gives 1, and a wrong command line
/// gives 2.
const SELECTED: u8 = 3;

/// The exit code of a command that only shows decisions. Without a request
/// for the special code, it is always a success.
pub(super) fn selection_code(
  is_requested: bool,
  is_selected: bool,
) -> ExitCode {
  if is_requested && is_selected {
    ExitCode::from(SELECTED)
  } else {
    ExitCode::SUCCESS
  }
}
