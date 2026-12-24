use calendar::Date;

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
  day_2025_01_01_plus_1_days: date("2025-01-01").plus_days(1)
    => date("2025-01-02");
  day_2025_01_31_plus_1_days: date("2025-01-31").plus_days(1)
    => date("2025-02-01");
  day_2025_12_31_plus_1_days: date("2025-12-31").plus_days(1)
    => date("2026-01-01");
  day_2024_02_28_plus_1_days: date("2024-02-28").plus_days(1)
    => date("2024-02-29");
  day_2024_02_28_plus_2_days: date("2024-02-28").plus_days(2)
    => date("2024-03-01");
  day_2025_02_28_plus_1_days: date("2025-02-28").plus_days(1)
    => date("2025-03-01");
  day_2025_03_01_plus_0_days: date("2025-03-01").plus_days(0)
    => date("2025-03-01");
  day_2025_01_15_plus_30_days: date("2025-01-15").plus_days(30)
    => date("2025-02-14");
  day_2025_06_30_plus_365_days: date("2025-06-30").plus_days(365)
    => date("2026-06-30");
  day_2024_01_01_plus_366_days: date("2024-01-01").plus_days(366)
    => date("2025-01-01");
  day_2025_01_31_plus_1_months: date("2025-01-31").plus_months(1)
    => date("2025-02-28");
  day_2024_01_31_plus_1_months: date("2024-01-31").plus_months(1)
    => date("2024-02-29");
  day_2025_01_15_plus_1_months: date("2025-01-15").plus_months(1)
    => date("2025-02-15");
  day_2025_12_15_plus_1_months: date("2025-12-15").plus_months(1)
    => date("2026-01-15");
  day_2025_11_30_plus_3_months: date("2025-11-30").plus_months(3)
    => date("2026-02-28");
  day_2025_03_31_plus_12_months: date("2025-03-31").plus_months(12)
    => date("2026-03-31");
  day_2024_02_29_plus_12_months: date("2024-02-29").plus_months(12)
    => date("2025-02-28");
  day_2025_05_05_plus_0_months: date("2025-05-05").plus_months(0)
    => date("2025-05-05");
  from_2025_01_01_to_2025_01_01: date("2025-01-01").days_until(date("2025-01-01"))
    => 0;
  from_2025_01_01_to_2025_01_31: date("2025-01-01").days_until(date("2025-01-31"))
    => 30;
  from_2024_01_01_to_2025_01_01: date("2024-01-01").days_until(date("2025-01-01"))
    => 366;
  from_2025_01_01_to_2026_01_01: date("2025-01-01").days_until(date("2026-01-01"))
    => 365;
  from_2025_03_01_to_2025_02_01: date("2025-03-01").days_until(date("2025-02-01"))
    => -28;
  from_1999_12_31_to_2000_01_01: date("1999-12-31").days_until(date("2000-01-01"))
    => 1;
  earlier_is_smaller: date("2025-01-31") < date("2025-02-01") => true;
  years_count_first: date("2024-12-31") < date("2025-01-01") => true;
  shows_zeros: date("0987-01-02").to_string() => "0987-01-02";
  first_day_has_number_zero: date("0001-01-01").number() => 0;
}
