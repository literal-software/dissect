use super::*;

fn tests(count: usize) -> BTreeSet<TestId> {
  (0..count)
    .map(|it| TestId::new("app", &format!("test_{it:03}")))
    .collect()
}

/// Without a record each test counts for 100 ms.
fn chunks(count: usize, seconds: u64, most: usize) -> Vec<Chunk> {
  let limits = Limits {
    target: Duration::from_secs(seconds),
    chunks: most,
  };
  split(&tests(count), &Record::default(), &[], limits)
}

#[test]
fn no_tests_need_no_chunk() {
  assert!(chunks(0, 10, 4).is_empty());
}

#[test]
fn a_short_run_stays_on_one_machine() {
  assert_eq!(chunks(20, 10, 8).len(), 1);
}

#[test]
fn a_long_run_is_split_evenly() {
  let found = chunks(300, 10, 8);

  assert_eq!(found.len(), 3);
  assert!(found.iter().all(|chunk| chunk.millis == 10_000));
}

#[test]
fn the_highest_number_of_chunks_holds() {
  assert_eq!(chunks(300, 1, 4).len(), 4);
  assert_eq!(chunks(300, 1, 0).len(), 1);
}

#[test]
fn each_test_is_in_one_chunk() {
  let found = chunks(101, 1, 7);
  let count: usize = found.iter().map(|chunk| chunk.tests.len()).sum();
  let union: BTreeSet<_> =
    found.into_iter().flat_map(|chunk| chunk.tests).collect();

  assert_eq!(count, 101);
  assert_eq!(union, tests(101));
}

#[test]
fn tests_that_belong_together_share_a_chunk() {
  let rule = Patterns::new(vec!["app test_00*".to_owned()]).unwrap();
  let limits = Limits {
    target: Duration::from_secs(1),
    chunks: 5,
  };
  let found = split(&tests(50), &Record::default(), &[rule], limits);

  let holds = |chunk: &&Chunk| {
    chunk
      .tests
      .iter()
      .any(|test| test.name.starts_with("test_00"))
  };
  assert_eq!(found.len(), 5);
  assert_eq!(found.iter().filter(holds).count(), 1);
}
