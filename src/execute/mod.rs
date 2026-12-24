//! Runs the selected tests and collects what each of them ran.
//!
//! Cargo and nextest can start each test program through a runner. This
//! program is that runner: [`worker`] starts the test with a profile file of
//! its own and writes a [`Trace`](crate::record::Trace) when it ends.

mod runner;
mod session;
pub(crate) mod worker;

pub(crate) use runner::{Execution, Tests, archive, run_archive};
