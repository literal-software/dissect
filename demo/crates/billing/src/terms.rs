use calendar::{Date, add_business_days, is_business_day};
use money::Amount;

/// The number of days until an invoice is due.
pub const PAYMENT_DAYS: u32 = 30;

/// The interest for each month, in basis points.
const INTEREST: i64 = 75;

/// The day on which an invoice is due. A weekend moves it to Monday.
pub fn due(issued: Date) -> Date {
  let date = issued.plus_days(PAYMENT_DAYS);

  if is_business_day(date) {
    date
  } else {
    add_business_days(date, 1)
  }
}

/// How many days a payment is late.
pub fn days_late(issued: Date, paid: Date) -> u32 {
  due(issued).days_until(paid).max(0) as u32
}

/// The interest for a late payment. Each started month counts.
pub fn interest(total: Amount, days_late: u32) -> Amount {
  let months = days_late.div_ceil(30);
  total.share(INTEREST * i64::from(months))
}
