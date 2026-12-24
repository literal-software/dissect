use crate::Date;

pub fn is_business_day(date: Date) -> bool {
  !date.weekday().is_weekend()
}

/// Moves forward by a number of days from Monday to Friday.
pub fn add_business_days(start: Date, days: u32) -> Date {
  let mut date = start;
  let mut left = days;

  while left > 0 {
    date = date.next();
    left -= u32::from(is_business_day(date));
  }

  date
}
