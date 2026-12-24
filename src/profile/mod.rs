//! Reads which functions ran from a raw LLVM profile.
//!
//! The runtime writes a `.profraw` file when a test process exits. Its layout
//! is private to LLVM and changes between versions, so an unknown version is
//! an error and never a guess.

mod header;
mod raw;

pub(crate) use raw::executed;
