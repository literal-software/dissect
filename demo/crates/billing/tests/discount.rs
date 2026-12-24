use billing::discount::points;
use money::{Amount, Currency};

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
  for_0_cents: points(Amount::new(0, Currency::Eur)) => 0;
  for_49999_cents: points(Amount::new(49999, Currency::Eur)) => 0;
  for_50000_cents: points(Amount::new(50000, Currency::Eur)) => 200;
  for_99999_cents: points(Amount::new(99999, Currency::Eur)) => 200;
  for_100000_cents: points(Amount::new(100000, Currency::Eur)) => 500;
  for_499999_cents: points(Amount::new(499999, Currency::Eur)) => 500;
  for_500000_cents: points(Amount::new(500000, Currency::Eur)) => 1000;
  for_10000000_cents: points(Amount::new(10000000, Currency::Eur)) => 1000;
  for_499_yen: points(Amount::new(499, Currency::Jpy)) => 0;
  for_500_yen: points(Amount::new(500, Currency::Jpy)) => 200;
  for_a_credit: points(Amount::new(-90_000, Currency::Eur)) => 0;
}
