use super::*;

const LINES: &str = "-Cdebuginfo=line-tables-only";

/// The options for a crate in a profile with this debug information.
fn options_of(debug: &str, has_marks: bool) -> Vec<&'static str> {
  let line = format!("--crate-name app -C debuginfo={debug}");
  let arguments: Vec<_> = line.split(' ').map(OsString::from).collect();
  let invocation = Invocation::parse(&arguments).unwrap();
  options(&invocation, has_marks)
}

#[test]
fn a_profile_with_debug_information_gets_line_tables() {
  assert!(options_of("2", false).contains(&LINES));
}

#[test]
fn a_profile_without_debug_information_gets_them_for_a_mark() {
  assert!(!options_of("0", false).contains(&LINES));
  assert!(options_of("0", true).contains(&LINES));
}

#[test]
fn only_a_mark_changes_how_the_debug_information_is_linked() {
  let is_split = |it: &&str| it.starts_with("-Csplit-debuginfo");
  let is_apple = cfg!(target_vendor = "apple");

  assert_eq!(options_of("0", true).iter().any(is_split), is_apple);
  assert!(!options_of("2", true).iter().any(is_split));
}
