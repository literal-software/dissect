use super::*;

#[test]
fn the_table_has_each_phase_once_and_the_total() {
  let mut timings = Timings::new();
  timings.add(Phase::Record, Duration::from_millis(20));
  timings.add(Phase::Build, Duration::from_millis(12_345));
  timings.add(Phase::Record, Duration::from_millis(5));

  let table = timings.table(Duration::from_millis(12_400));
  let expected = "\
Time of each phase:
  read the record            0.025 s
  build with Cargo          12.345 s
  other                      0.030 s
  total                     12.400 s
";
  assert_eq!(table, expected);
}

#[test]
fn a_time_is_recorded_only_between_the_start_and_the_end() {
  assert_eq!(time(Phase::Index, || 1), 1);
  assert_eq!(finish(), None);

  start();
  let result: Result<(), &str> = time(Phase::Index, || Err("broken"));
  assert_eq!(result, Err("broken"));

  let table = finish().unwrap();
  assert!(table.contains("  make the index "), "{table}");
  assert_eq!(finish(), None);
}
