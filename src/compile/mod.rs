//! Builds the tests with coverage and summarizes each crate.
//!
//! Cargo calls this program in place of `rustc` for each workspace crate.
//! [`wrapper`] adds the coverage options and turns the IR of the crate into a
//! small [`Summary`](crate::fingerprint::Summary). Cargo's own rules decide
//! which crates are compiled again, so an unchanged crate keeps its summary.

mod build;
mod dependencies;
mod invocation;
mod program;
mod setup;
pub mod wrapper;

pub use build::{Build, build};
pub use program::Program;
pub use setup::instrument;
