//! The commands that spread a run over several machines: `plan`,
//! `run --chunk` and `merge`.

mod chunk;
mod merge;
mod plan;
mod verdict;

use std::path::{Path, PathBuf};

pub(in crate::cli) use chunk::chunk;
pub(in crate::cli) use merge::merge;
pub(in crate::cli) use plan::plan;

/// Where a part writes its results when no option names a file.
fn results_file(folder: &Path, number: usize) -> PathBuf {
  folder.join(format!("results-{number}"))
}
