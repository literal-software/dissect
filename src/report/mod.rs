//! Writes decisions and lookups for people and for scripts.

mod explanation;
mod json;
mod lookup;
mod summary;
mod words;

pub(crate) use explanation::explanation;
pub(crate) use json::Decisions;
pub(crate) use lookup::Lookup;
pub(crate) use summary::Summary;
pub(crate) use words::{Words, count, up_to_date};
