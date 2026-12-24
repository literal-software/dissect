/// The tax rate of a country in basis points.
pub fn points(country: &str) -> i64 {
  match country {
    "DE" => 1_900,
    "FR" | "AT" => 2_000,
    "ES" | "NL" => 2_100,
    "IT" => 2_200,
    "SE" | "DK" => 2_500,
    "JP" => 1_000,
    _ => 0,
  }
}
