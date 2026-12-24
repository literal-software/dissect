//! The commands.

mod analysis;
mod arguments;
mod commands;

use std::process::ExitCode;

use anyhow::Result;
use clap::Parser;

use arguments::{Cargo, Command};

/// Reads the command line and runs the command.
///
/// # Errors
///
/// Returns an error when the command cannot do its work. A test that fails
/// gives an exit code and not an error.
pub fn run() -> Result<ExitCode> {
  let Cargo::Dissect(arguments) = Cargo::parse();

  match arguments.command {
    Command::Run(options) => match options.chunk {
      Some(_) => commands::chunk(&options),
      None => commands::run(&options),
    },
    Command::Record(options) => commands::record(&options),
    Command::Status(options) => commands::status(&options),
    Command::Explain(options) => commands::explain(&options),
    Command::Plan(options) => commands::plan(&options),
    Command::Merge(options) => commands::merge(&options),
  }
}
