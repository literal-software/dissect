//! Shows with the exit code whether a test is selected.

use crate::support::Project;

/// The exit code of a command.
fn code(project: &Project, arguments: &[&str]) -> Option<i32> {
  project.dissect(arguments).status.code()
}

#[test]
fn the_exit_code_shows_whether_a_test_is_selected() {
  let project = Project::recorded();
  let status = ["status", "--exit-code"];
  let json = ["status", "--exit-code", "--json"];
  let affected = ["explain", "cart total", "--exit-code"];
  let other = ["explain", "greets", "--exit-code"];

  for arguments in [&status[..], &json, &affected, &other] {
    assert_eq!(code(&project, arguments), Some(0), "{arguments:?}");
  }

  project.edit(
    "shop/src/cart.rs",
    "price).sum()",
    "price).sum::<u32>() + 1",
  );
  assert_eq!(code(&project, &status), Some(3));
  assert_eq!(code(&project, &json), Some(3));
  assert_eq!(code(&project, &affected), Some(3));
  assert_eq!(code(&project, &other), Some(0));

  // Without the option, a selected test is no special end.
  assert_eq!(code(&project, &["status"]), Some(0));
  assert_eq!(code(&project, &["status", "--json"]), Some(0));
  assert_eq!(code(&project, &["explain", "cart total"]), Some(0));
}

#[test]
fn the_exit_code_of_an_error_stays_different() {
  let project = Project::new();
  let unknown = ["explain", "nothing", "--exit-code"];
  assert_eq!(code(&project, &unknown), Some(1));
  assert_eq!(code(&project, &["status", "--exit-codes"]), Some(2));

  project.edit("shop/src/cart.rs", "price).sum()", "price).total()");
  assert_eq!(code(&project, &["status", "--exit-code"]), Some(1));
}
