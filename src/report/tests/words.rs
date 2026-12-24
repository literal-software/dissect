use super::*;

#[test]
fn a_count_has_separators_and_the_right_noun() {
  assert_eq!(count(0, "test"), "0 tests");
  assert_eq!(count(1, "test"), "1 test");
  assert_eq!(count(999, "test"), "999 tests");
  assert_eq!(count(4_605, "test"), "4,605 tests");
  assert_eq!(count(1_234_567, "test"), "1,234,567 tests");
}
