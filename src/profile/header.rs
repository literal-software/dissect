//! The header of a raw profile and the sizes that it gives.

use anyhow::{Context, Result, bail, ensure};

/// `\xffnlprofr\x81`, the mark of a 64-bit profile, in little-endian order.
const MAGIC: u64 = 0xff6c_7072_6f66_7281;

/// The low half of the version field. The high half holds option flags.
const VERSION_BITS: u64 = 0xffff_ffff;

/// Where the parts of a profile are, in bytes.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Layout {
  /// The number of functions.
  pub functions: usize,
  /// The offset of the first function record.
  pub records: usize,
  /// The size of one function record.
  pub record_size: usize,
  /// The offset of the number of counters inside a record.
  pub count_field: usize,
  /// The offset of the first counter.
  pub counters: usize,
  /// The distance from the records to the counters while the program ran.
  pub counters_delta: u64,
}

/// The positions of the header fields of one format version.
struct Format {
  fields: usize,
  counters_delta: usize,
  /// Sizes that are zero unless the program uses MC/DC or uniform counters.
  unsupported: std::ops::RangeInclusive<usize>,
  record_size: usize,
  count_field: usize,
}

/// LLVM 19 to 22.
const VERSION_10: Format = Format {
  fields: 16,
  counters_delta: 10,
  unsupported: 7..=8,
  record_size: 64,
  count_field: 48,
};

/// LLVM 23.
const VERSION_11: Format = Format {
  fields: 19,
  counters_delta: 13,
  unsupported: 7..=11,
  record_size: 72,
  count_field: 56,
};

impl Layout {
  /// Reads the header.
  pub fn read(profile: &[u8]) -> Result<Self> {
    ensure!(
      word(profile, 0)? == MAGIC,
      "it is not a 64-bit LLVM profile"
    );

    let format = match word(profile, 1)? & VERSION_BITS {
      10 => VERSION_10,
      11 => VERSION_11,
      other => bail!(
        "cargo-dissect cannot read version {other} of the LLVM profile \
         format. It reads the profiles of Rust 1.85 and later"
      ),
    };

    for field in format.unsupported.clone() {
      ensure!(word(profile, field)? == 0, "it holds unknown counters");
    }

    let functions = size(profile, 3)?;
    let records = format.fields * 8 + size(profile, 2)?;
    let after_records = size(profile, 4)?;

    Ok(Self {
      functions,
      records,
      record_size: format.record_size,
      count_field: format.count_field,
      counters: records + functions * format.record_size + after_records,
      counters_delta: word(profile, format.counters_delta)?,
    })
  }
}

/// The 64-bit field at this position of the header.
fn word(profile: &[u8], field: usize) -> Result<u64> {
  read_u64(profile, field * 8)
}

fn size(profile: &[u8], field: usize) -> Result<usize> {
  Ok(usize::try_from(word(profile, field)?)?)
}

/// Reads eight bytes at an offset.
pub(super) fn read_u64(bytes: &[u8], at: usize) -> Result<u64> {
  let part = bytes.get(at..at + 8).context("the profile is too short")?;
  Ok(u64::from_le_bytes(part.try_into()?))
}

/// Reads four bytes at an offset.
pub(super) fn read_u32(bytes: &[u8], at: usize) -> Result<u32> {
  let part = bytes.get(at..at + 4).context("the profile is too short")?;
  Ok(u32::from_le_bytes(part.try_into()?))
}
