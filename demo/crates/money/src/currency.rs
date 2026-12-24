use serde::{Deserialize, Serialize};

/// A currency that the shop accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Currency {
  Eur,
  Usd,
  Gbp,
  Jpy,
}

impl Currency {
  /// The number of digits after the decimal point.
  pub fn digits(self) -> usize {
    match self {
      Self::Jpy => 0,
      Self::Eur | Self::Usd | Self::Gbp => 2,
    }
  }

  /// The number of smallest units in one main unit.
  pub fn scale(self) -> i64 {
    match self.digits() {
      0 => 1,
      _ => 100,
    }
  }

  pub fn code(self) -> &'static str {
    match self {
      Self::Eur => "EUR",
      Self::Usd => "USD",
      Self::Gbp => "GBP",
      Self::Jpy => "JPY",
    }
  }

  pub fn symbol(self) -> &'static str {
    match self {
      Self::Eur => "€",
      Self::Usd => "$",
      Self::Gbp => "£",
      Self::Jpy => "¥",
    }
  }

  pub fn from_code(code: &str) -> Option<Self> {
    [Self::Eur, Self::Usd, Self::Gbp, Self::Jpy]
      .into_iter()
      .find(|currency| currency.code() == code)
  }
}
