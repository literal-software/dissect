use money::{Amount, Currency::*, ParseError};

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
  whole: "12 EUR".parse::<Amount>() => Ok(Amount::new(1200, Eur));
  two_digits: "12.34 EUR".parse::<Amount>() => Ok(Amount::new(1234, Eur));
  one_digit: "12.3 EUR".parse::<Amount>() => Ok(Amount::new(1230, Eur));
  leading_zero: "0.05 USD".parse::<Amount>() => Ok(Amount::new(5, Usd));
  negative: "-1.50 GBP".parse::<Amount>() => Ok(Amount::new(-150, Gbp));
  negative_cents: "-0.05 EUR".parse::<Amount>() => Ok(Amount::new(-5, Eur));
  yen: "1200 JPY".parse::<Amount>() => Ok(Amount::new(1200, Jpy));
  spaces_around: "  7 EUR ".parse::<Amount>() => Ok(Amount::new(700, Eur));
  point_at_the_end: "7. EUR".parse::<Amount>() => Ok(Amount::new(700, Eur));
  zero: "0 EUR".parse::<Amount>() => Ok(Amount::new(0, Eur));
  three_digits: "1.234 EUR".parse::<Amount>() => Err(ParseError::Digits);
  yen_with_digits: "1.5 JPY".parse::<Amount>() => Err(ParseError::Digits);
  no_currency: "12.34".parse::<Amount>() => Err(ParseError::Currency);
  unknown_currency: "12 XYZ".parse::<Amount>() => Err(ParseError::Currency);
  empty: "".parse::<Amount>() => Err(ParseError::Currency);
  letters: "ab EUR".parse::<Amount>() => Err(ParseError::Number);
  no_number: "- EUR".parse::<Amount>() => Err(ParseError::Number);
  only_a_point: ". EUR".parse::<Amount>() => Err(ParseError::Number);
  two_signs: "--1 EUR".parse::<Amount>() => Err(ParseError::Number);
  plus_sign: "+1 EUR".parse::<Amount>() => Err(ParseError::Number);
  letters_after_the_point: "1.x EUR".parse::<Amount>()
    => Err(ParseError::Number);
  comma: "1,5 EUR".parse::<Amount>() => Err(ParseError::Number);
  message_for_a_currency: ParseError::Currency.to_string()
    => "unknown currency";
  message_for_a_number: ParseError::Number.to_string() => "not a number";
}
