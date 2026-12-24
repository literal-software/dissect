use super::*;

#[test]
fn a_time_has_a_number_and_a_unit() {
  assert_eq!(duration("90").unwrap(), Duration::from_secs(90));
  assert_eq!(duration("2m").unwrap(), Duration::from_secs(120));
  assert!(duration("two").is_err());
  assert!(duration("2d").is_err());
}
