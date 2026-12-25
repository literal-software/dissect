//! Splits a run over several machines.
//!
//! One machine builds the tests, selects them and writes a [`Plan`]. Each
//! other machine runs one [`Chunk`] of it. The last one merges the results
//! into the record.

mod bundle;
mod chunk;
mod document;
mod machines;
mod state;

pub(crate) use bundle::Bundle;
pub(crate) use chunk::{Chunk, Limits, split};
use document::Document;
pub(crate) use machines::{Machine, Size, machines};
pub(crate) use state::Plan;
