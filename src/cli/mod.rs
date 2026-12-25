//! The commands.

mod arguments;
mod commands;
mod state;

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
pub(crate) fn run() -> Result<ExitCode> {
  let Cargo::Dissect(arguments) = Cargo::parse();

  match arguments.command {
    Command::Run(options) => match options.chunk {
      Some(_) => commands::chunk(&options),
      None => commands::run(&options),
    },
    Command::Record(options) => commands::record(&options),
    Command::Status(options) => commands::status(&options),
    Command::Explain(options) => commands::explain(&options),
    Command::Tests(options) => commands::lookup(&options),
    Command::Report(options) => commands::report(&options),
    Command::Machines(options) => commands::choose_machines(&options),
    Command::Libraries(options) => commands::libraries(&options),
    Command::Compile(options) => commands::compile(&options),
    Command::Plan(options) => commands::plan(&options),
    Command::Merge(options) => commands::merge(&options),
  }
}
