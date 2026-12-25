//! Finds the functions of a build that no recorded test ran.
//!
//! The index has every counted function, and the record has those that each
//! test ran. The difference is of use only without the code of the tests and
//! with one entry for each function of the source.

mod functions;
mod instances;
mod path;
mod product;
mod ran;
mod untested;

pub(crate) use functions::Covered;
pub(crate) use untested::{Inputs, Untested};

/// A function that no test ran, for the tests of the reports.
#[cfg(test)]
pub(crate) fn sample(path: &str, source: Option<(&str, u32)>) -> Covered {
  use crate::fingerprint::SourceLine;

  Covered {
    path: path.to_owned(),
    source: source.map(|(file, line)| SourceLine {
      file: file.to_owned(),
      line,
    }),
    ignored: false,
    coverage: ran::Coverage::Never,
  }
}
