//! Writes decisions for people and for scripts.

mod explanation;
mod json;
mod summary;
mod words;

pub(crate) use explanation::explanation;
pub(crate) use json::Decisions;
pub(crate) use summary::Summary;
pub(crate) use words::{Words, count, up_to_date};
