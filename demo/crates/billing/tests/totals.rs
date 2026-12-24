use billing::{Invoice, Line};
use calendar::Date;
use money::{Amount, Currency};

/// An invoice with one line for each price in cents.
fn invoice(country: &str, prices: &[i64]) -> Invoice {
  let line = |price: &i64| Line {
    label: "Tea".to_owned(),
    quantity: 1,
    price: Amount::new(*price, Currency::Eur),
  };

  Invoice {
    number: 7,
    customer: "Ada".to_owned(),
    country: country.to_owned(),
    issued: Date::new(2025, 1, 15).unwrap(),
    currency: Currency::Eur,
    lines: prices.iter().map(line).collect(),
  }
}

/// Makes one test of each line.
macro_rules! cases {
  ($($name:ident: $actual:expr => $expected:expr;)*) => {
    $(
      #[test]
      fn $name() {
        assert_eq!($actual, $expected);
      }
    )*
  };
}

cases! {
  nothing_subtotal: invoice("DE", &[]).subtotal().units => 0;
  nothing_discount: invoice("DE", &[]).discount().units => 0;
  nothing_tax: invoice("DE", &[]).tax().units => 0;
  nothing_total: invoice("DE", &[]).total().units => 0;
  one_line_subtotal: invoice("DE", &[1000]).subtotal().units => 1000;
  one_line_discount: invoice("DE", &[1000]).discount().units => 0;
  one_line_tax: invoice("DE", &[1000]).tax().units => 190;
  one_line_total: invoice("DE", &[1000]).total().units => 1190;
  two_lines_subtotal: invoice("FR", &[1000, 2050]).subtotal().units => 3050;
  two_lines_discount: invoice("FR", &[1000, 2050]).discount().units => 0;
  two_lines_tax: invoice("FR", &[1000, 2050]).tax().units => 610;
  two_lines_total: invoice("FR", &[1000, 2050]).total().units => 3660;
  small_discount_subtotal: invoice("IT", &[60000]).subtotal().units => 60000;
  small_discount_discount: invoice("IT", &[60000]).discount().units => 1200;
  small_discount_tax: invoice("IT", &[60000]).tax().units => 12936;
  small_discount_total: invoice("IT", &[60000]).total().units => 71736;
  medium_discount_subtotal: invoice("SE", &[60000, 60000]).subtotal().units
    => 120000;
  medium_discount_discount: invoice("SE", &[60000, 60000]).discount().units
    => 6000;
  medium_discount_tax: invoice("SE", &[60000, 60000]).tax().units => 28500;
  medium_discount_total: invoice("SE", &[60000, 60000]).total().units => 142500;
  large_discount_subtotal: invoice("ES", &[700000]).subtotal().units => 700000;
  large_discount_discount: invoice("ES", &[700000]).discount().units => 70000;
  large_discount_tax: invoice("ES", &[700000]).tax().units => 132300;
  large_discount_total: invoice("ES", &[700000]).total().units => 762300;
  credit_subtotal: invoice("DE", &[1000, -1500]).subtotal().units => -500;
  credit_discount: invoice("DE", &[1000, -1500]).discount().units => 0;
  credit_tax: invoice("DE", &[1000, -1500]).tax().units => -95;
  credit_total: invoice("DE", &[1000, -1500]).total().units => -595;
  abroad_subtotal: invoice("US", &[1999]).subtotal().units => 1999;
  abroad_discount: invoice("US", &[1999]).discount().units => 0;
  abroad_tax: invoice("US", &[1999]).tax().units => 0;
  abroad_total: invoice("US", &[1999]).total().units => 1999;
}
