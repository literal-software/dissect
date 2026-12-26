use super::*;

/// Whether a build of the environment `now` stays, after a build of the
/// environment `before`.
fn stays(before: &str, now: &str, has_marks: bool, has_lines: bool) -> bool {
  let folder = tempfile::tempdir().unwrap();
  let marker = folder.path().join("environment");
  fs::write(&marker, before).unwrap();

  if !has_lines {
    fs::write(folder.path().join(WITHOUT_LINES), "").unwrap();
  }

  is_current(&marker, now, || has_marks)
}

#[test]
fn a_build_without_lines_stays_until_there_is_a_mark() {
  assert!(stays("a", "a", false, false));
  assert!(!stays("a", "a", true, false));
}

#[test]
fn a_mark_keeps_a_build_with_lines() {
  assert!(stays("a", "a", true, true));
}

#[test]
fn a_build_of_another_environment_does_not_stay() {
  assert!(!stays("a", "b", false, true));
}
