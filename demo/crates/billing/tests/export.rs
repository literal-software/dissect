use billing::export::{quoted, to_csv, to_json};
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
  quotes_a_comma: quoted("a,b") => "\"a,b\"";
  quotes_a_quote: quoted("a\"b") => "\"a\"\"b\"";
  keeps_a_word: quoted("tea") => "tea";
  keeps_an_empty_field: quoted("") => "";
  csv_without_lines: to_csv(&invoice("DE", &[]))
    => "label,quantity,price,total\n";
  csv_with_a_line: to_csv(&invoice("DE", &[350])).lines().nth(1)
    => Some("Tea,1,€3.50,€3.50");
  json_number: to_json(&invoice("DE", &[350]))["invoice"]["number"] => 7;
  json_customer: to_json(&invoice("DE", &[350]))["invoice"]["customer"]
    => "Ada";
  json_label: to_json(&invoice("DE", &[350]))["invoice"]["lines"][0]["label"]
    => "Tea";
  json_currency: to_json(&invoice("DE", &[350]))["total"]["currency"] => "Eur";
  json_tax: to_json(&invoice("DE", &[1000]))["tax"]["units"] => 190;
  json_total: to_json(&invoice("DE", &[1000]))["total"]["units"] => 1190;
  json_year: to_json(&invoice("DE", &[]))["invoice"]["issued"]["year"] => 2025;
}
