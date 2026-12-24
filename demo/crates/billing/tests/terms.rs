use billing::terms::{days_late, due, interest};
use calendar::Date;
use money::{Amount, Currency};

fn date(text: &str) -> Date {
  text.parse().unwrap()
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
  due_after_2025_01_01: due(date("2025-01-01")) => date("2025-01-31");
  due_after_2025_01_15: due(date("2025-01-15")) => date("2025-02-14");
  due_after_2025_01_02: due(date("2025-01-02")) => date("2025-02-03");
  due_after_2025_01_31: due(date("2025-01-31")) => date("2025-03-03");
  due_after_2024_01_30: due(date("2024-01-30")) => date("2024-02-29");
  due_after_2025_12_01: due(date("2025-12-01")) => date("2025-12-31");
  due_after_2025_05_01: due(date("2025-05-01")) => date("2025-06-02");
  due_after_2025_11_27: due(date("2025-11-27")) => date("2025-12-29");
  paid_on_2025_01_10: days_late(date("2025-01-01"), date("2025-01-10")) => 0;
  paid_on_2025_01_31: days_late(date("2025-01-01"), date("2025-01-31")) => 0;
  paid_on_2025_02_01: days_late(date("2025-01-01"), date("2025-02-01")) => 1;
  paid_on_2025_04_01: days_late(date("2025-01-01"), date("2025-04-01")) => 60;
  interest_after_0_days: interest(Amount::new(100_000, Currency::Eur), 0).units
    => 0;
  interest_after_1_days: interest(Amount::new(100_000, Currency::Eur), 1).units
    => 750;
  interest_after_30_days: interest(Amount::new(100_000, Currency::Eur), 30).units
    => 750;
  interest_after_31_days: interest(Amount::new(100_000, Currency::Eur), 31).units
    => 1500;
  interest_after_60_days: interest(Amount::new(100_000, Currency::Eur), 60).units
    => 1500;
  interest_after_90_days: interest(Amount::new(100_000, Currency::Eur), 90).units
    => 2250;
  interest_after_365_days: interest(Amount::new(100_000, Currency::Eur), 365).units
    => 9750;
}
