use calendar::Date;
use money::{Amount, Currency};
use serde::Serialize;

use crate::{discount, tax};

/// One position of an invoice.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Line {
  pub label: String,
  pub quantity: u32,
  pub price: Amount,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Invoice {
  pub number: u32,
  pub customer: String,
  pub country: String,
  pub issued: Date,
  pub currency: Currency,
  pub lines: Vec<Line>,
}

impl Line {
  pub fn total(&self) -> Amount {
    self.price.times(self.quantity)
  }
}

impl Invoice {
  pub fn subtotal(&self) -> Amount {
    let zero = Amount::zero(self.currency);
    self.lines.iter().fold(zero, |sum, line| sum + line.total())
  }

  pub fn discount(&self) -> Amount {
    let subtotal = self.subtotal();
    subtotal.share(discount::points(subtotal))
  }

  pub fn net(&self) -> Amount {
    self.subtotal() - self.discount()
  }

  pub fn tax(&self) -> Amount {
    self.net().share(tax::points(&self.country))
  }

  pub fn total(&self) -> Amount {
    self.net() + self.tax()
  }
}
