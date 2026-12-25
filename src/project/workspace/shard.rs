//! Divides the test programs over several machines that compile at the same
//! time.
//!
//! The machines do not talk to each other. Each one calculates the same
//! division from the names of the programs, so none is left out.

use std::cmp::Reverse;
use std::fmt;
use std::str::FromStr;

use anyhow::{Context, Error, Result, ensure};
use serde::{Deserialize, Serialize};

use super::targets::Group;
use crate::fingerprint::Digest;

/// One machine of several, such as `1/3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Shard {
  /// The number of this machine, from 1.
  number: usize,
  /// The number of machines.
  total: usize,
}

impl Shard {
  /// The groups of this machine.
  ///
  /// # Errors
  ///
  /// Returns an error when there are fewer groups than machines. Cargo
  /// compiles every program when it gets no name.
  pub(super) fn pick(self, groups: Vec<Group>) -> Result<Vec<Group>> {
    ensure!(
      groups.len() >= self.total,
      "{} machines are too many: the test programs make {} groups",
      self.total,
      groups.len()
    );

    let shards = divide(groups, self.total);
    let position = self.number - 1;
    shards.into_iter().nth(position).context("no such shard")
  }

  /// Every shard of a run.
  pub fn all(total: usize) -> impl Iterator<Item = Self> {
    (1..=total).map(move |number| Self { number, total })
  }

  /// A file name for this shard.
  pub fn file_name(self) -> String {
    format!("{}-of-{}", self.number, self.total)
  }
}

impl FromStr for Shard {
  type Err = Error;

  fn from_str(text: &str) -> Result<Self> {
    let (number, total) = text
      .split_once('/')
      .context("a shard has a number and a total, such as 1/3")?;
    let (number, total) = (number.parse()?, total.parse()?);

    ensure!(
      (1..=total).contains(&number),
      "the number of a shard is from 1 to {total}"
    );
    Ok(Self { number, total })
  }
}

impl fmt::Display for Shard {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(formatter, "{}/{}", self.number, self.total)
  }
}

/// Gives each machine about the same amount of work.
///
/// A program that moves to another machine has no record there and runs once
/// more. So each group has a fixed order of machines, and takes the first one
/// with room: a new program then moves few others.
fn divide(mut groups: Vec<Group>, total: usize) -> Vec<Vec<Group>> {
  let effort: u64 = groups.iter().map(|it| it.effort).sum();
  let room = effort.div_ceil(total as u64);
  let mut shards = vec![Vec::new(); total];
  let mut loads = vec![0; total];

  // The largest group goes first, while there is room for it.
  groups.sort_by_key(|it| (Reverse(it.effort), it.flags.clone()));

  for group in groups {
    let mut order: Vec<_> = (0..total).collect();
    order.sort_by_key(|shard| Digest::of(format!("{:?} {shard}", group.flags)));

    let free = order.iter().find(|it| loads[**it] + group.effort <= room);
    let emptiest = order.iter().min_by_key(|it| loads[**it]);

    if let Some(shard) = free.or(emptiest) {
      loads[*shard] += group.effort;
      shards[*shard].push(group);
    }
  }

  fill_empty(&mut shards);
  shards
}

/// Takes a group from the longest list for each machine without one.
fn fill_empty(shards: &mut [Vec<Group>]) {
  while let Some(empty) = shards.iter().position(Vec::is_empty) {
    let longest = shards.iter_mut().max_by_key(|it| it.len());

    let Some(group) = longest.filter(|it| it.len() > 1).and_then(Vec::pop)
    else {
      return;
    };

    shards[empty].push(group);
  }
}

#[cfg(test)]
#[path = "tests/shard.rs"]
mod tests;
