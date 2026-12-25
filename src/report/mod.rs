//! Writes decisions, lookups and rankings for people and for scripts.

mod explanation;
mod json;
mod lookup;
mod ranking;
mod summary;
mod untested;
mod words;

pub(crate) use explanation::explanation;
pub(crate) use json::Decisions;
pub(crate) use lookup::Lookup;
pub(crate) use ranking::Ranking;
pub(crate) use summary::Summary;
pub(crate) use untested::{UntestedList, untested};
use words::{NO_RECORD, time};
pub(crate) use words::{Words, count, up_to_date};
