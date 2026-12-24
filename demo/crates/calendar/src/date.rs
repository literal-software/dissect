use std::fmt;

use serde::{Deserialize, Serialize};

use crate::Weekday;

const MONTHS: [u32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/// A day of the calendar.
#[derive(
  Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub struct Date {
  pub year: i32,
  pub month: u32,
  pub day: u32,
}

pub fn is_leap_year(year: i32) -> bool {
  year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// The number of days in a month, from 1 to 12.
pub fn days_in_month(year: i32, month: u32) -> u32 {
  let leap_day = u32::from(month == 2 && is_leap_year(year));
  MONTHS[month as usize - 1] + leap_day
}

impl Date {
  pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
    let is_valid = (1..=12).contains(&month)
      && (1..=days_in_month(year, month)).contains(&day);
    is_valid.then_some(Self { year, month, day })
  }

  /// The number of days since 1 January of the year 1.
  pub fn number(self) -> i32 {
    let years = self.year - 1;
    let before = years * 365 + years / 4 - years / 100 + years / 400;
    let months: u32 = (1..self.month)
      .map(|month| days_in_month(self.year, month))
      .sum();
    before + (months + self.day) as i32 - 1
  }

  pub fn next(self) -> Self {
    if self.day < days_in_month(self.year, self.month) {
      return Self {
        day: self.day + 1,
        ..self
      };
    }

    if self.month < 12 {
      return Self {
        month: self.month + 1,
        day: 1,
        ..self
      };
    }

    Self {
      year: self.year + 1,
      month: 1,
      day: 1,
    }
  }

  pub fn plus_days(self, days: u32) -> Self {
    (0..days).fold(self, |date, _| date.next())
  }

  /// The same day in a later month, or the last day of a shorter month.
  pub fn plus_months(self, months: u32) -> Self {
    let index = self.month - 1 + months;
    let year = self.year + (index / 12) as i32;
    let month = index % 12 + 1;
    let day = self.day.min(days_in_month(year, month));
    Self { year, month, day }
  }

  pub fn days_until(self, other: Self) -> i32 {
    other.number() - self.number()
  }

  pub fn weekday(self) -> Weekday {
    Weekday::from_number(self.number())
  }
}

impl fmt::Display for Date {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(
      formatter,
      "{:04}-{:02}-{:02}",
      self.year, self.month, self.day
    )
  }
}
