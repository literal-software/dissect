//! Helpers for the programs that this program starts.

use std::process::{ExitCode, ExitStatus};

/// The exit code of a finished program. A program that a signal stopped has
/// no code of its own.
pub(crate) fn exit_code(status: ExitStatus) -> ExitCode {
  let code = status.code().and_then(|code| u8::try_from(code).ok());
  code.map_or(ExitCode::FAILURE, ExitCode::from)
}
