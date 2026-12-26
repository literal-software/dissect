use super::*;

#[test]
fn a_count_has_separators_and_the_right_noun() {
  assert_eq!(count(0, "test"), "0 tests");
  assert_eq!(count(1, "test"), "1 test");
  assert_eq!(count(999, "test"), "999 tests");
  assert_eq!(count(4_605, "test"), "4,605 tests");
  assert_eq!(count(1_234_567, "test"), "1,234,567 tests");
}

#[test]
fn a_time_has_the_unit_that_a_person_reads() {
  assert_eq!(time(0), "0 ms");
  assert_eq!(time(999), "999 ms");
  assert_eq!(time(1_000), "1.0 s");
  assert_eq!(time(1_249), "1.2 s");
  assert_eq!(time(59_949), "59.9 s");
  assert_eq!(time(59_950), "1 min 0 s");
  assert_eq!(time(125_000), "2 min 5 s");
  assert_eq!(time(3_599_499), "59 min 59 s");
  assert_eq!(time(3_599_500), "1 h 0 min");
  assert_eq!(time(8_100_000), "2 h 15 min");
}
