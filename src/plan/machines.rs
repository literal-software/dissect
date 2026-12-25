//! Gives each machine some of the shards.
//!
//! The number of shards is fixed, so each shard finds its record. The number
//! of machines follows the number of affected tests.

use std::cmp::Reverse;

use serde::Serialize;

use crate::forecast::Forecast;
use crate::project::Shard;

/// How long a machine probably compiles the programs of one shard, in
/// milliseconds. The tests of a shard often take less time.
const COMPILE_MILLIS: u64 = 30_000;

/// The shards of one machine.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Machine {
  /// The number of the machine, from 1.
  pub number: usize,
  /// The shards, such as `1/8 4/8`.
  pub shards: String,
}

/// The highest number of machines, and the tests for each of them.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Size {
  /// The number of affected tests for one machine.
  pub tests: usize,
  /// The highest number of machines.
  pub machines: usize,
}

/// Divides the shards over as few machines as the size allows. Without a
/// shard there is no machine.
pub(crate) fn machines(
  mut shards: Vec<(Shard, Forecast)>,
  size: Size,
) -> Vec<Machine> {
  if shards.is_empty() {
    return Vec::new();
  }

  let tests: usize = shards.iter().map(|(_, it)| it.tests).sum();
  let most = size.machines.clamp(1, shards.len());
  let count = tests.div_ceil(size.tests.max(1)).clamp(1, most);
  let mut machines = vec![(0, Vec::new()); count];

  // The longest shard goes first, always to the machine with the least work.
  shards.sort_by_key(|(_, it)| Reverse(it.millis));

  for (shard, forecast) in shards {
    if let Some((millis, taken)) = machines.iter_mut().min_by_key(|it| it.0) {
      *millis += forecast.millis + COMPILE_MILLIS;
      taken.push(shard.to_string());
    }
  }

  let machines = machines.into_iter().enumerate();
  machines
    .map(|(position, (_, shards))| Machine {
      number: position + 1,
      shards: shards.join(" "),
    })
    .collect()
}

#[cfg(test)]
#[path = "tests/machines.rs"]
mod tests;
