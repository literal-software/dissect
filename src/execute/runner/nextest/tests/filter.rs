use super::*;

fn many(program: &str, count: usize) -> Vec<TestId> {
  let name = |number| format!("module::a_rather_long_test_name_{number}");
  (0..count)
    .map(|it| TestId::new(program, &name(it)))
    .collect()
}

#[test]
fn tests_are_grouped_by_program() {
  let tests = [
    TestId::new("app", "one"),
    TestId::new("app::api", "three"),
    TestId::new("app", "two"),
  ];

  assert_eq!(
    expressions(&tests),
    [
      "binary_id(=app) & (test(=one) | test(=two))",
      "binary_id(=app::api) & (test(=three))",
    ]
  );
}

#[test]
fn an_archive_has_each_program_once() {
  let tests = [
    TestId::new("app", "one"),
    TestId::new("app", "two"),
    TestId::new("app::api", "three"),
  ];

  assert_eq!(
    programs(&tests.into()),
    [
      "--filterset=binary_id(=app)",
      "--filterset=binary_id(=app::api)"
    ]
  );
}

#[test]
fn special_characters_are_escaped() {
  let tests = [TestId::new("app", "case(1, 2)")];
  assert_eq!(
    expressions(&tests),
    [r"binary_id(=app) & (test(=case(1\, 2\)))"]
  );
}

#[test]
fn a_long_list_is_split_into_arguments_that_fit() {
  let found = expressions(&many("app", 5_000));

  assert!(found.len() > 1);
  assert!(found.iter().all(|it| it.len() <= ARGUMENT_LIMIT + 100));
}

#[test]
fn a_list_that_is_too_long_runs_its_largest_program_as_a_whole() {
  let mut tests = many("large", 20_000);
  tests.push(TestId::new("small", "one"));

  assert_eq!(
    expressions(&tests),
    ["binary_id(=large)", "binary_id(=small) & (test(=one))"]
  );
}
