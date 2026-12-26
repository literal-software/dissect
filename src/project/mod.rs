//! The workspace: where it is, how it is set up and which files it has.

mod dependencies;
mod environment;
mod files;
mod manifest;
mod settings;
mod workspace;

pub(crate) use dependencies::Dependencies;
pub(crate) use environment::{Environment, host};
pub(crate) use files::{
  Files, MARK, Named, Readable, TestCode, add_declared, items_after,
  mark_generated, relative, source_files,
};
#[cfg(test)]
pub(crate) use settings::FileRule;
pub(crate) use settings::{Patterns, Runner, Settings};
pub(crate) use workspace::{BuildOptions, Shard, Workspace};
