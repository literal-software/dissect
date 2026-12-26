//! The commands.

mod arguments;
mod commands;
mod state;

use std::process::ExitCode;

use anyhow::Result;
use clap::Parser;

use arguments::{Cargo, Command};

use crate::timings;

/// Reads the command line and runs the command.
///
/// # Errors
///
/// Returns an error when the command cannot do its work. A test that fails
/// gives an exit code and not an error.
pub(crate) fn run() -> Result<ExitCode> {
  let Cargo::Dissect(arguments) = Cargo::parse();

  if arguments.timings {
    timings::start();
  }

  let result = run_command(arguments.command);

  // A command that ends with an error has a table too.
  if let Some(table) = timings::finish() {
    eprint!("{table}");
  }

  result
}

fn run_command(command: Command) -> Result<ExitCode> {
  match command {
    Command::Run(options) => match options.chunk {
      Some(_) => commands::chunk(&options),
      None => commands::run(&options),
    },
    Command::Record(options) => commands::record(&options),
    Command::Status(options) => commands::status(&options),
    Command::Explain(options) => commands::explain(&options),
    Command::Tests(options) => commands::lookup(&options),
    Command::Report(options) => commands::report(&options),
    Command::Untested(options) => commands::untested(&options),
    Command::Machines(options) => commands::choose_machines(&options),
    Command::Libraries(options) => commands::libraries(&options),
    Command::Compile(options) => commands::compile(&options),
    Command::Plan(options) => commands::plan(&options),
    Command::Merge(options) => commands::merge(&options),
  }
}
