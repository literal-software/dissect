//! Splits a run over several machines.
//!
//! One machine builds the tests, selects them and writes a [`Bundle`]. Each
//! other machine runs one [`Chunk`] of it. The last one merges the results
//! into the record.

mod bundle;
mod chunk;
mod document;

pub(crate) use bundle::Bundle;
pub(crate) use chunk::{Chunk, Limits, split};
pub(crate) use document::Document;
