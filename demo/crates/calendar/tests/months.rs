use calendar::{Date, days_in_month, is_leap_year};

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
  year_1900_is_not_leap: is_leap_year(1900) => false;
  year_1996_is_leap: is_leap_year(1996) => true;
  year_2000_is_leap: is_leap_year(2000) => true;
  year_2023_is_not_leap: is_leap_year(2023) => false;
  year_2024_is_leap: is_leap_year(2024) => true;
  year_2025_is_not_leap: is_leap_year(2025) => false;
  year_2100_is_not_leap: is_leap_year(2100) => false;
  year_2400_is_leap: is_leap_year(2400) => true;
  january: days_in_month(2025, 1) => 31;
  february: days_in_month(2025, 2) => 28;
  march: days_in_month(2025, 3) => 31;
  april: days_in_month(2025, 4) => 30;
  may: days_in_month(2025, 5) => 31;
  june: days_in_month(2025, 6) => 30;
  july: days_in_month(2025, 7) => 31;
  august: days_in_month(2025, 8) => 31;
  september: days_in_month(2025, 9) => 30;
  october: days_in_month(2025, 10) => 31;
  november: days_in_month(2025, 11) => 30;
  december: days_in_month(2025, 12) => 31;
  february_in_a_leap_year: days_in_month(2024, 2) => 29;
  february_in_1900: days_in_month(1900, 2) => 28;
  valid_date: Date::new(2024, 2, 29).is_some() => true;
  no_leap_day: Date::new(2025, 2, 29).is_some() => false;
  no_month_zero: Date::new(2025, 0, 1).is_some() => false;
  no_month_13: Date::new(2025, 13, 1).is_some() => false;
  no_day_zero: Date::new(2025, 1, 0).is_some() => false;
  no_day_32: Date::new(2025, 1, 32).is_some() => false;
}
