use money::Amount;

/// The smallest subtotal in main units, and its discount in basis points.
const STEPS: [(i64, i64); 3] = [(5_000, 1_000), (1_000, 500), (500, 200)];

/// The discount for a subtotal in basis points.
pub fn points(subtotal: Amount) -> i64 {
  let whole = subtotal.units / subtotal.currency.scale();
  let step = STEPS.iter().find(|(smallest, _)| whole >= *smallest);
  step.map_or(0, |(_, points)| *points)
}
