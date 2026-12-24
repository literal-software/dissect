use super::*;

#[test]
fn each_kind_of_target_has_the_name_that_nextest_gives_it() {
  assert_eq!(program_id("app", &TargetKind::Lib, "app"), "app");
  assert_eq!(program_id("app", &TargetKind::Test, "api"), "app::api");
  assert_eq!(program_id("app", &TargetKind::Bin, "cli"), "app::bin/cli");
}
