use calendar::{Date, ParseError};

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
  usual: "2025-03-31".parse()
    => Ok::<_, ParseError>(Date::new(2025, 3, 31).unwrap());
  one_digit: "2025-3-1".parse()
    => Ok::<_, ParseError>(Date::new(2025, 3, 1).unwrap());
  leap_day: "2024-02-29".parse()
    => Ok::<_, ParseError>(Date::new(2024, 2, 29).unwrap());
  no_leap_day: "2025-02-29".parse() => Err::<Date, _>(ParseError);
  month_13: "2025-13-01".parse() => Err::<Date, _>(ParseError);
  day_zero: "2025-01-00".parse() => Err::<Date, _>(ParseError);
  two_parts: "2025-01".parse() => Err::<Date, _>(ParseError);
  four_parts: "2025-01-01-01".parse() => Err::<Date, _>(ParseError);
  letters: "2025-ab-01".parse() => Err::<Date, _>(ParseError);
  empty: "".parse() => Err::<Date, _>(ParseError);
  slashes: "2025/01/01".parse() => Err::<Date, _>(ParseError);
  space: " 2025-01-01".parse() => Err::<Date, _>(ParseError);
  message: ParseError.to_string() => "a date looks like 2026-03-31";
}
