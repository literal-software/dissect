//! The function records and their counters.

use std::collections::BTreeSet;

use anyhow::{Context, Result};

use super::header::{Layout, read_u32, read_u64};

/// The offset of the counter pointer inside a function record.
const COUNTER_FIELD: usize = 16;

/// The functions with a counter above zero. Each is named by the hash that
/// [`Index::by_reference`](crate::fingerprint::Index::by_reference) takes.
///
/// # Errors
///
/// Returns an error when the format is unknown or the file is damaged.
pub(crate) fn executed(profile: &[u8]) -> Result<BTreeSet<u64>> {
  let layout = Layout::read(profile)?;
  let mut found = BTreeSet::new();

  for position in 0..layout.functions {
    let record = layout.records + position * layout.record_size;

    if has_run(profile, &layout, position, record)? {
      found.insert(read_u64(profile, record)?);
    }
  }

  Ok(found)
}

/// Whether one of the function's counters is above zero.
fn has_run(
  profile: &[u8],
  layout: &Layout,
  position: usize,
  record: usize,
) -> Result<bool> {
  // The pointer is relative to its own record, as it was in memory.
  let from_record = read_u64(profile, record + COUNTER_FIELD)?;
  let record_offset = (position * layout.record_size) as u64;
  let offset = from_record
    .wrapping_add(record_offset)
    .wrapping_sub(layout.counters_delta);

  // One byte above zero in any counter shows that the function ran.
  let count = read_u32(profile, record + layout.count_field)? as usize;
  let start = layout.counters + usize::try_from(offset)?;
  let counters = profile
    .get(start..start + count * 8)
    .context("a counter is outside the profile")?;

  Ok(counters.iter().any(|byte| *byte != 0))
}

#[cfg(test)]
#[path = "raw_tests.rs"]
mod tests;
