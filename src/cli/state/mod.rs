//! The state of a project, in the two steps that most commands share.
//!
//! [`Project`] is what can be read without a build. [`Project::analyze`]
//! builds the tests and gives an [`Analysis`].

mod analysis;
mod project;

pub(super) use analysis::Analysis;
pub(super) use project::Project;
