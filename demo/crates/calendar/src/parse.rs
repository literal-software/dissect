use std::fmt;
use std::str::FromStr;

use crate::Date;

/// The text is not a date such as `2026-03-31`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseError;

impl fmt::Display for ParseError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str("a date looks like 2026-03-31")
  }
}

impl std::error::Error for ParseError {}

impl FromStr for Date {
  type Err = ParseError;

  fn from_str(text: &str) -> Result<Self, ParseError> {
    let parts: Vec<&str> = text.split('-').collect();
    let [year, month, day] = parts[..] else {
      return Err(ParseError);
    };

    let date = Self::new(number(year)?, number(month)?, number(day)?);
    date.ok_or(ParseError)
  }
}

fn number<T: FromStr>(text: &str) -> Result<T, ParseError> {
  text.parse().map_err(|_| ParseError)
}
