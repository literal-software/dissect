use std::fmt;
use std::ops::{Add, Neg, Sub};

use serde::{Deserialize, Serialize};

use crate::Currency;

/// The number of basis points in the whole.
const WHOLE: i64 = 10_000;

/// An amount in the smallest unit of its currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Amount {
  pub units: i64,
  pub currency: Currency,
}

impl Amount {
  pub fn new(units: i64, currency: Currency) -> Self {
    Self { units, currency }
  }

  pub fn zero(currency: Currency) -> Self {
    Self::new(0, currency)
  }

  pub fn times(self, count: u32) -> Self {
    Self::new(self.units * i64::from(count), self.currency)
  }

  /// A share in basis points. Half a unit rounds away from zero.
  pub fn share(self, points: i64) -> Self {
    let product = self.units * points;
    let half = WHOLE / 2 * product.signum();
    Self::new((product + half) / WHOLE, self.currency)
  }

  /// Splits the amount into parts that differ by at most one unit.
  pub fn split(self, parts: u32) -> Vec<Self> {
    let parts = i64::from(parts);
    let rest = self.units % parts;
    let part = |position| self.units / parts + i64::from(position < rest);

    (0..parts)
      .map(|position| Self::new(part(position), self.currency))
      .collect()
  }

  pub fn is_negative(self) -> bool {
    self.units < 0
  }

  fn assert_same_currency(self, other: Self) {
    assert_eq!(self.currency, other.currency, "the currencies differ");
  }
}

impl Add for Amount {
  type Output = Self;

  fn add(self, other: Self) -> Self {
    self.assert_same_currency(other);
    Self::new(self.units + other.units, self.currency)
  }
}

impl Sub for Amount {
  type Output = Self;

  fn sub(self, other: Self) -> Self {
    self + -other
  }
}

impl Neg for Amount {
  type Output = Self;

  fn neg(self) -> Self {
    Self::new(-self.units, self.currency)
  }
}

impl fmt::Display for Amount {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    let sign = if self.is_negative() { "-" } else { "" };
    let units = self.units.abs();
    let scale = self.currency.scale();
    write!(
      formatter,
      "{sign}{}{}",
      self.currency.symbol(),
      units / scale
    )?;

    if self.currency.digits() > 0 {
      write!(formatter, ".{:02}", units % scale)?;
    }

    Ok(())
  }
}
