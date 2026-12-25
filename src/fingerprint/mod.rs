//! Fingerprints of compiled functions.
//!
//! The compiler writes the LLVM IR of each workspace crate. [`ir`] reads it
//! into a [`Summary`]: one digest and the outgoing references of each item.
//! [`Index`] joins the summaries of a build and gives each recorded function
//! one digest that also covers the code that a recording cannot see.

mod digest;
mod index;
pub(crate) mod ir;
mod summary;
mod symbol;

pub(crate) use digest::{Digest, Hasher};
#[cfg(test)]
pub(crate) use index::reference_of;
pub(crate) use index::{Function, Index};
pub(crate) use summary::{
  Definition, Names, Role, SourceLine, Summary, Uncalled,
};
