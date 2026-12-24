use money::Currency;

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
  euro_has_two_digits: Currency::Eur.digits() => 2;
  euro_scale: Currency::Eur.scale() => 100;
  euro_code: Currency::Eur.code() => "EUR";
  euro_from_code: Currency::from_code("EUR") => Some(Currency::Eur);
  dollar_has_two_digits: Currency::Usd.digits() => 2;
  dollar_scale: Currency::Usd.scale() => 100;
  dollar_code: Currency::Usd.code() => "USD";
  dollar_from_code: Currency::from_code("USD") => Some(Currency::Usd);
  pound_has_two_digits: Currency::Gbp.digits() => 2;
  pound_scale: Currency::Gbp.scale() => 100;
  pound_code: Currency::Gbp.code() => "GBP";
  pound_from_code: Currency::from_code("GBP") => Some(Currency::Gbp);
  yen_has_no_digits: Currency::Jpy.digits() => 0;
  yen_scale: Currency::Jpy.scale() => 1;
  yen_code: Currency::Jpy.code() => "JPY";
  yen_from_code: Currency::from_code("JPY") => Some(Currency::Jpy);
  lower_case_code_is_unknown: Currency::from_code("eur") => None;
  empty_code_is_unknown: Currency::from_code("") => None;
}
