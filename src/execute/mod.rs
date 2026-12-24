//! Runs the selected tests and collects what each of them ran.
//!
//! Cargo and nextest can start each test program through a runner. This
//! program is that runner: [`worker`] starts the test with a profile file of
//! its own and writes a [`Trace`](crate::record::Trace) when it ends.

mod cargo_test;
mod filter;
mod nextest;
mod runner;
mod session;
pub mod worker;

pub use nextest::{archive, run_archive};
pub use runner::{Execution, Finished, Tests};
pub use session::Session;
