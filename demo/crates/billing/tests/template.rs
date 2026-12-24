use billing::template::{fill, letter};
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
  letter_number: letter(&invoice("DE", &[1000])).lines().next()
    => Some("Invoice 00007");
  letter_customer: letter(&invoice("DE", &[1000])).lines().nth(1)
    => Some("Ada");
  letter_dates: letter(&invoice("DE", &[1000])).lines().nth(3)
    => Some("Issued 2025-01-15, due 2025-02-14");
  letter_total: letter(&invoice("DE", &[1000])).lines().last()
    => Some("Total €11.90");
  fills_a_name: fill("Dear {customer}", &invoice("DE", &[])) => "Dear Ada";
  fills_a_name_twice: fill("{number} {number}", &invoice("DE", &[]))
    => "00007 00007";
  keeps_other_text: fill("{other}", &invoice("DE", &[])) => "{other}";
}
