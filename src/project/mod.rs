//! The workspace: where it is, how it is set up and which files it has.

mod environment;
mod files;
mod settings;
mod workspace;

pub(crate) use environment::{Environment, host};
pub(crate) use files::{Files, Readable, mark_generated, relative};
#[cfg(test)]
pub(crate) use settings::FileRule;
pub(crate) use settings::{Patterns, Runner, Settings};
pub(crate) use workspace::{BuildOptions, Workspace};
