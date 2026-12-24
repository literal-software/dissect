//! Runs only the tests that a change affects.
//!
//! The work goes through these modules, in this order:
//!
//! 1. [`project`] finds the workspace, its settings and its files.
//! 2. [`compile`] builds the tests with coverage and keeps a summary of the
//!    code of each crate.
//! 3. [`fingerprint`] gives each compiled function one digest.
//! 4. [`select`] compares these digests with the [`record`] of each test.
//! 5. [`execute`] runs the selected tests. [`profile`] reads which functions
//!    each of them ran, and the record takes that over.
//!
//! [`plan`] splits step 5 over several machines. [`report`] writes the
//! results for people, and [`cli`] joins everything into commands.

pub mod cli;
pub mod compile;
pub mod execute;
pub mod fingerprint;
pub mod plan;
pub mod profile;
pub mod project;
pub mod record;
pub mod report;
pub mod select;
pub mod storage;
