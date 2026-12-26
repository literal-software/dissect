//! Decides which tests a change affects.

mod changes;
mod combine;
mod decision;
mod selection;
#[cfg(test)]
#[path = "tests/support.rs"]
mod support;

pub(crate) use changes::{Cause, Changes};
pub(crate) use combine::combine;
pub(crate) use decision::{Decision, Reason};
pub(crate) use selection::Selection;
