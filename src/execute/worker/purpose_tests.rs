use std::collections::HashMap;

use super::*;
use crate::execute::session::ProgramTask;

fn arguments(line: &str) -> Vec<OsString> {
  line.split(' ').map(OsString::from).collect()
}

#[test]
fn the_test_name_can_stand_on_either_side() {
  let expected = Some("api::saves".to_owned());

  assert_eq!(
    exact_name(&arguments("api::saves --exact --nocapture")),
    expected
  );
  assert_eq!(
    exact_name(&arguments("--exact api::saves --nocapture")),
    expected
  );
}

#[test]
fn a_listing_has_no_test_name() {
  assert_eq!(exact_name(&arguments("--list --format terse")), None);
}

#[test]
fn a_whole_program_is_recorded_skipped_or_forwarded() {
  let program = |id: &str, selected| ProgramTask {
    id: id.into(),
    selected,
  };
  let task = Task::WholePrograms(HashMap::from([
    ("/t/a".into(), program("a", true)),
    ("/t/b".into(), program("b", false)),
  ]));
  let purpose_of = |path: &str| purpose(&task, Path::new(path), &[]);

  assert_eq!(purpose_of("/t/a"), Purpose::Record(TestId::whole("a")));
  assert_eq!(purpose_of("/t/b"), Purpose::Skip("b".to_owned()));
  assert_eq!(purpose_of("/t/doc"), Purpose::Forward);
}
