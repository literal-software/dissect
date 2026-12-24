//! Reads the textual LLVM IR of one crate.
//!
//! LLVM prints a module in a fixed order: globals, functions, metadata. The
//! reader depends on that order. It keeps the constants in memory and hashes
//! each function while it reads it.

mod constants;
mod function;
mod metadata;
mod reader;
mod scan;

pub use reader::read;
