//! Times on the command line.

use std::time::Duration;

use anyhow::{Context, Result, bail};

/// Reads a time such as `90s`, `2m` or `1h`.
pub(super) fn duration(text: &str) -> Result<Duration> {
  let split = text.find(|it: char| !it.is_ascii_digit());
  let (number, unit) = text.split_at(split.unwrap_or(text.len()));
  let number: u64 = number
    .parse()
    .context("a time starts with a number, such as 2m")?;

  let seconds = match unit {
    "s" | "" => 1,
    "m" => 60,
    "h" => 60 * 60,
    _ => bail!("`{unit}` is not a unit of time. Use s, m or h"),
  };

  Ok(Duration::from_secs(number.saturating_mul(seconds)))
}

#[cfg(test)]
#[path = "duration_tests.rs"]
mod tests;
