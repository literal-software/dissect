//! Decides which tests a change affects.

mod changes;
mod decision;
mod selection;

pub(crate) use changes::{Cause, Changes};
pub(crate) use decision::{Decision, Reason};
pub(crate) use selection::Selection;
