use super::*;

#[track_caller]
fn check(line: &str, expected: bool) {
  let arguments: Vec<_> = line.split_whitespace().map(str::to_owned).collect();
  assert_eq!(can_leave_out_tests(&arguments), expected, "{line}");
}

#[test]
fn options_for_the_output_and_the_threads_leave_out_nothing() {
  for line in [
    "",
    "--nocapture",
    "--no-capture",
    "--show-output",
    "-q",
    "--quiet",
    "--color always",
    "--color=always",
    "--format terse",
    "--format=terse",
    "--test-threads 1",
    "--test-threads=1",
    "--include-ignored",
    "-Z unstable-options --report-time",
    "-Zunstable-options --format json",
  ] {
    check(line, false);
  }
}

#[test]
fn filters_and_lists_can_leave_out_tests() {
  for line in [
    "total",
    "--skip total",
    "--skip=total",
    "--exact total",
    "--exact",
    "--ignored",
    "--list",
    "--bench",
    "--test",
    "--exclude-should-panic",
    "--fail-fast",
    "--help",
  ] {
    check(line, true);
  }
}

#[test]
fn a_filter_between_harmless_options_counts() {
  check("--nocapture total --quiet", true);
  check("--test-threads 1 total", true);
  check("--test-threads=1 2", true);
  check("--quiet -- total", true);
}

#[test]
fn an_unknown_argument_can_leave_out_tests() {
  for line in [
    "--new-option",
    "--new-option=1",
    "--quiet=1",
    "-Z other",
    "-Z",
    "-qh",
    "--color",
    "--color --list",
  ] {
    check(line, true);
  }
}
