use std::{fs, io, path::Path};

use money::Amount;

use crate::Line;

/// Why a price list cannot be read.
#[derive(Debug)]
pub enum ImportError {
  File(io::Error),
  /// The number of the row, from 1.
  Row(usize),
}

/// Reads a price list with rows such as `Tea;2;3.50 EUR`.
pub fn read(path: &Path) -> Result<Vec<Line>, ImportError> {
  let text = fs::read_to_string(path).map_err(ImportError::File)?;
  parse(&text)
}

pub fn parse(text: &str) -> Result<Vec<Line>, ImportError> {
  let rows = text.lines().enumerate();

  rows
    .filter(|(_, row)| !row.trim().is_empty() && !row.starts_with('#'))
    .map(|(index, row)| line(row).ok_or(ImportError::Row(index + 1)))
    .collect()
}

fn line(row: &str) -> Option<Line> {
  let mut fields = row.split(';');

  Some(Line {
    label: fields.next()?.trim().to_owned(),
    quantity: fields.next()?.trim().parse().ok()?,
    price: fields.next()?.parse::<Amount>().ok()?,
  })
}
