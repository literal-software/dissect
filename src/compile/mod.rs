//! Builds the tests with coverage and summarizes each crate.
//!
//! Cargo calls this program in place of `rustc` for each workspace crate.
//! [`wrapper`] adds the coverage options and turns the IR of the crate into a
//! small [`Summary`](crate::fingerprint::Summary). Cargo's own rules decide
//! which crates are compiled again, so an unchanged crate keeps its summary.

mod build;
mod summaries;
mod unit;
pub(crate) mod wrapper;

pub(crate) use build::{
  Build, Program, build, build_dependencies, instrument, prune, restore_times,
};
