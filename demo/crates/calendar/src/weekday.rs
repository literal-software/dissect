use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weekday {
  Monday,
  Tuesday,
  Wednesday,
  Thursday,
  Friday,
  Saturday,
  Sunday,
}

impl Weekday {
  const ALL: [Self; 7] = [
    Self::Monday,
    Self::Tuesday,
    Self::Wednesday,
    Self::Thursday,
    Self::Friday,
    Self::Saturday,
    Self::Sunday,
  ];

  /// The first day of the year 1 was a Monday.
  pub(crate) fn from_number(number: i32) -> Self {
    Self::ALL[number.rem_euclid(7) as usize]
  }

  pub fn is_weekend(self) -> bool {
    matches!(self, Self::Saturday | Self::Sunday)
  }
}

impl fmt::Display for Weekday {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    let name = format!("{self:?}");
    formatter.write_str(&name[..3])
  }
}
