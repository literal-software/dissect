//! Decides which tests a change affects.

mod changes;
mod decision;
mod selection;

pub use changes::{Cause, Changes};
pub use decision::{Decision, Reason};
pub use selection::Selection;
