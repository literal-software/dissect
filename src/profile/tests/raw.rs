use super::*;

/// Writes a profile with one record per list of counters. The reference of a
/// function is its position plus one.
fn profile(version: u64, functions: &[&[u64]]) -> Vec<u8> {
  let (fields, delta_field, record_size, count_field) = match version {
    10 => (16, 10, 64, 48),
    _ => (19, 13, 72, 56),
  };
  let delta = 0u64.wrapping_sub(500);

  let mut header = vec![0u64; fields];
  header[0] = 0xff6c_7072_6f66_7281;
  header[1] = version;
  header[3] = functions.len() as u64;
  header[delta_field] = delta;

  let mut bytes: Vec<u8> = header
    .iter()
    .flat_map(|field| field.to_le_bytes())
    .collect();
  let mut counters = Vec::new();

  for (position, counts) in functions.iter().enumerate() {
    let mut record = vec![0u8; record_size];
    let pointer = delta
      .wrapping_sub((position * record_size) as u64)
      .wrapping_add(counters.len() as u64);

    record[..8].copy_from_slice(&(position as u64 + 1).to_le_bytes());
    record[16..24].copy_from_slice(&pointer.to_le_bytes());
    record[count_field..count_field + 4]
      .copy_from_slice(&(counts.len() as u32).to_le_bytes());

    bytes.extend(record);
    counters.extend(counts.iter().flat_map(|count| count.to_le_bytes()));
  }

  bytes.extend(counters);
  bytes
}

#[test]
fn only_functions_with_a_count_are_found() {
  for version in [10, 11] {
    let bytes = profile(version, &[&[0, 0], &[3], &[0, 1]]);
    assert_eq!(executed(&bytes).unwrap(), BTreeSet::from([2, 3]));
  }
}

#[test]
fn an_empty_profile_has_no_functions() {
  assert!(executed(&profile(11, &[])).unwrap().is_empty());
}

#[test]
fn an_unknown_version_is_an_error() {
  let error = executed(&profile(99, &[])).unwrap_err();
  assert!(error.to_string().contains("version 99"));
}

#[test]
fn a_file_of_another_kind_is_an_error() {
  assert!(executed(b"not a profile at all").is_err());
}

#[test]
fn a_short_file_is_an_error() {
  let mut bytes = profile(11, &[&[1], &[1]]);
  bytes.truncate(bytes.len() - 8);
  assert!(executed(&bytes).is_err());
}
