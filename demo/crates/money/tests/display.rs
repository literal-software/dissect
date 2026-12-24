use money::{Amount, Currency::*};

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
  zero: Amount::new(0, Eur).to_string() => "€0.00";
  one_cent: Amount::new(1, Eur).to_string() => "€0.01";
  ten_cents: Amount::new(10, Eur).to_string() => "€0.10";
  one_euro: Amount::new(100, Eur).to_string() => "€1.00";
  euros_and_cents: Amount::new(1234, Eur).to_string() => "€12.34";
  large: Amount::new(123456789, Eur).to_string() => "€1234567.89";
  negative_cent: Amount::new(-1, Eur).to_string() => "-€0.01";
  negative_euros: Amount::new(-1234, Eur).to_string() => "-€12.34";
  dollars: Amount::new(995, Usd).to_string() => "$9.95";
  pounds: Amount::new(2050, Gbp).to_string() => "£20.50";
  yen: Amount::new(1200, Jpy).to_string() => "¥1200";
  negative_yen: Amount::new(-5, Jpy).to_string() => "-¥5";
  zero_yen: Amount::new(0, Jpy).to_string() => "¥0";
  zero_dollars: Amount::new(0, Usd).to_string() => "$0.00";
}
