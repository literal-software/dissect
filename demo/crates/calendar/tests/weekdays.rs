use calendar::{Date, Weekday, add_business_days, is_business_day};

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
  weekday_of_2025_01_01: date("2025-01-01").weekday() => Weekday::Wednesday;
  weekday_of_2024_02_29: date("2024-02-29").weekday() => Weekday::Thursday;
  weekday_of_2000_01_01: date("2000-01-01").weekday() => Weekday::Saturday;
  weekday_of_1999_12_31: date("1999-12-31").weekday() => Weekday::Friday;
  weekday_of_1970_01_01: date("1970-01-01").weekday() => Weekday::Thursday;
  weekday_of_2025_12_25: date("2025-12-25").weekday() => Weekday::Thursday;
  weekday_of_2026_03_31: date("2026-03-31").weekday() => Weekday::Tuesday;
  weekday_of_1900_01_01: date("1900-01-01").weekday() => Weekday::Monday;
  weekday_of_2100_07_04: date("2100-07-04").weekday() => Weekday::Sunday;
  weekday_of_2026_06_07: date("2026-06-07").weekday() => Weekday::Sunday;
  monday_is_no_weekend: Weekday::Monday.is_weekend() => false;
  tuesday_is_no_weekend: Weekday::Tuesday.is_weekend() => false;
  wednesday_is_no_weekend: Weekday::Wednesday.is_weekend() => false;
  thursday_is_no_weekend: Weekday::Thursday.is_weekend() => false;
  friday_is_no_weekend: Weekday::Friday.is_weekend() => false;
  saturday_is_a_weekend: Weekday::Saturday.is_weekend() => true;
  sunday_is_a_weekend: Weekday::Sunday.is_weekend() => true;
  monday_is_short: Weekday::Monday.to_string() => "Mon";
  tuesday_is_short: Weekday::Tuesday.to_string() => "Tue";
  wednesday_is_short: Weekday::Wednesday.to_string() => "Wed";
  thursday_is_short: Weekday::Thursday.to_string() => "Thu";
  friday_is_short: Weekday::Friday.to_string() => "Fri";
  saturday_is_short: Weekday::Saturday.to_string() => "Sat";
  sunday_is_short: Weekday::Sunday.to_string() => "Sun";
  day_2025_01_03_plus_1_business_days: add_business_days(date("2025-01-03"), 1)
    => date("2025-01-06");
  day_2025_01_04_plus_1_business_days: add_business_days(date("2025-01-04"), 1)
    => date("2025-01-06");
  day_2025_01_05_plus_1_business_days: add_business_days(date("2025-01-05"), 1)
    => date("2025-01-06");
  day_2025_01_06_plus_5_business_days: add_business_days(date("2025-01-06"), 5)
    => date("2025-01-13");
  day_2025_01_06_plus_4_business_days: add_business_days(date("2025-01-06"), 4)
    => date("2025-01-10");
  day_2025_01_10_plus_10_business_days: add_business_days(date("2025-01-10"), 10)
    => date("2025-01-24");
  day_2025_12_31_plus_2_business_days: add_business_days(date("2025-12-31"), 2)
    => date("2026-01-02");
  day_2025_01_06_plus_0_business_days: add_business_days(date("2025-01-06"), 0)
    => date("2025-01-06");
  saturday_is_no_business_day: is_business_day(date("2025-01-04")) => false;
  friday_is_a_business_day: is_business_day(date("2025-01-03")) => true;
}
