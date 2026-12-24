//! Writes decisions for people and for scripts.

mod explanation;
mod json;
mod summary;
mod words;

pub use explanation::explanation;
pub use json::Decisions;
pub use summary::Summary;
pub use words::{Words, count};
