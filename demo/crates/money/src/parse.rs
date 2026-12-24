use std::fmt;
use std::str::FromStr;

use crate::{Amount, Currency};

/// Why a text is not an amount.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
  Currency,
  Number,
  Digits,
}

impl fmt::Display for ParseError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.write_str(match self {
      Self::Currency => "unknown currency",
      Self::Number => "not a number",
      Self::Digits => "too many digits after the point",
    })
  }
}

impl std::error::Error for ParseError {}

impl FromStr for Amount {
  type Err = ParseError;

  /// Reads a text such as `12.50 EUR`.
  fn from_str(text: &str) -> Result<Self, ParseError> {
    let (number, code) =
      text.trim().rsplit_once(' ').ok_or(ParseError::Currency)?;
    let currency = Currency::from_code(code).ok_or(ParseError::Currency)?;

    let (number, sign) = match number.strip_prefix('-') {
      Some(rest) => (rest, -1),
      None => (number, 1),
    };
    let (whole, part) = number.split_once('.').unwrap_or((number, ""));

    if part.len() > currency.digits() {
      return Err(ParseError::Digits);
    }

    let whole = digits(whole)?;
    let part = match part {
      "" => 0,
      part => digits(&format!("{part:0<width$}", width = currency.digits()))?,
    };

    Ok(Self::new(
      sign * (whole * currency.scale() + part),
      currency,
    ))
  }
}

fn digits(text: &str) -> Result<i64, ParseError> {
  let is_number = text.bytes().all(|byte| byte.is_ascii_digit());
  let number = text.parse().ok().filter(|_| is_number);
  number.ok_or(ParseError::Number)
}
