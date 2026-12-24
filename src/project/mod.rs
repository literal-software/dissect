//! The workspace: where it is, how it is set up and which files it has.

mod environment;
mod files;
mod options;
mod pattern;
mod readable;
mod settings;
mod workspace;

pub use environment::{Environment, host};
pub use files::{CACHE_TAG, Files, mark_generated, relative};
pub use options::BuildOptions;
pub use pattern::Patterns;
pub use readable::Readable;
pub use settings::{FileRule, Runner, Settings};
pub use workspace::Workspace;
