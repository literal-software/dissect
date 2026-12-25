use super::*;

const SIZE: Size = Size {
  tests: 100,
  machines: 8,
};

/// Shards with these numbers of tests, each of 10 milliseconds.
fn shards(tests: &[usize]) -> Vec<(Shard, Forecast)> {
  let forecasts = tests.iter().map(|tests| Forecast {
    tests: *tests,
    millis: *tests as u64 * 10,
  });
  Shard::all(tests.len()).zip(forecasts).collect()
}

/// The shards of each machine.
fn divided(tests: &[usize], size: Size) -> Vec<String> {
  let machines = machines(shards(tests), size).into_iter();
  machines.map(|it| it.shards).collect()
}

#[test]
fn the_number_of_tests_decides() {
  assert_eq!(divided(&[1; 8], SIZE).len(), 1);
  assert_eq!(divided(&[30; 8], SIZE).len(), 3);
  assert_eq!(divided(&[5000; 8], SIZE).len(), 8);
}

#[test]
fn a_shard_without_tests_still_compiles_on_a_machine() {
  assert_eq!(divided(&[0, 0], SIZE), ["1/2 2/2"]);
}

#[test]
fn no_shard_needs_no_machine() {
  assert!(divided(&[], SIZE).is_empty());
}

#[test]
fn a_machine_has_at_least_one_shard() {
  assert_eq!(divided(&[900, 900], SIZE).len(), 2);
  assert_eq!(
    divided(
      &[900; 4],
      Size {
        machines: 3,
        ..SIZE
      }
    )
    .len(),
    3
  );
  assert_eq!(
    divided(
      &[900],
      Size {
        machines: 0,
        ..SIZE
      }
    )
    .len(),
    1
  );
}

#[test]
fn a_shard_that_compiles_for_long_shares_no_machine() {
  let forecast = |millis| Forecast { tests: 50, millis };
  let times = [90_000, 10_000, 20_000, 60_000];
  let shards = Shard::all(4).zip(times.map(forecast)).collect();

  let machines = machines(shards, SIZE);
  let shards: Vec<_> = machines.iter().map(|it| it.shards.as_str()).collect();
  assert_eq!(shards, ["1/4", "4/4 3/4 2/4"]);
}

#[test]
fn a_long_shard_has_a_machine_of_its_own() {
  let tests = [10, 10, 9000, 10];
  let size = Size {
    machines: 2,
    ..SIZE
  };
  assert_eq!(divided(&tests, size), ["3/4", "1/4 2/4 4/4"]);
}
