//! Fingerprints of compiled functions.
//!
//! The compiler writes the LLVM IR of each workspace crate. [`ir`] reads it
//! into a [`Summary`]: one digest and the outgoing references of each item.
//! [`Index`] joins the summaries of a build and gives each recorded function
//! one digest that also covers the code that a recording cannot see.

mod digest;
mod graph;
mod index;
pub mod ir;
mod summary;
pub mod symbol;

pub use digest::{Digest, Hasher};
pub use index::{Function, FunctionId, Index, reference_of};
pub use summary::{Definition, Role, SourceLine, Summary};
