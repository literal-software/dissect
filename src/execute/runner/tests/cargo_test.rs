use super::*;

fn programs() -> Vec<Program> {
  let program = |id: &str| Program {
    id: id.to_owned(),
    path: id.into(),
  };
  vec![program("a"), program("b")]
}

fn ids(with_ignored: bool) -> BTreeSet<TestId> {
  let ids = ["a", "b"].into_iter();
  ids.map(|id| TestId::whole(id, with_ignored)).collect()
}

#[test]
fn a_run_without_the_ignored_tests_has_its_own_entries() {
  let tests = list(&programs(), false);

  assert_eq!(tests.active, ids(false));
  assert!(tests.active.is_disjoint(&ids(true)));
}

#[test]
fn a_run_with_the_ignored_tests_has_its_own_entries() {
  assert_eq!(list(&programs(), true).active, ids(true));
}

#[test]
fn the_entries_of_the_other_run_stay_in_the_record() {
  let both: BTreeSet<_> = ids(false).union(&ids(true)).cloned().collect();

  assert_eq!(list(&programs(), false).all, both);
  assert_eq!(list(&programs(), true).all, both);
}
