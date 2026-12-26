//! The arguments that `cargo test` passes to each test program.

/// The options that change only the output, or that add tests.
const HARMLESS: [&str; 7] = [
  "--nocapture",
  "--no-capture",
  "--show-output",
  "--quiet",
  "-q",
  "--report-time",
  "--include-ignored",
];

/// The harmless options with a value.
const HARMLESS_WITH_VALUE: [&str; 3] =
  ["--color", "--format", "--test-threads"];

/// The only value of `-Z`. It allows other options and has no other effect.
const UNSTABLE: &str = "unstable-options";

/// Whether a test program can leave out tests with these arguments. An
/// unknown argument counts as one that can.
pub(super) fn can_leave_out_tests(arguments: &[String]) -> bool {
  let mut rest = arguments.iter().map(String::as_str);

  while let Some(argument) = rest.next() {
    let is_harmless = if HARMLESS_WITH_VALUE.contains(&argument) {
      rest.next().is_some_and(is_value)
    } else if argument == "-Z" {
      rest.next() == Some(UNSTABLE)
    } else {
      is_harmless_alone(argument)
    };

    if !is_harmless {
      return true;
    }
  }

  false
}

fn is_value(argument: &str) -> bool {
  !argument.starts_with('-')
}

/// Whether an argument that has its value in it, or no value, is harmless.
fn is_harmless_alone(argument: &str) -> bool {
  if let Some((option, _)) = argument.split_once('=') {
    return HARMLESS_WITH_VALUE.contains(&option);
  }

  HARMLESS.contains(&argument) || argument.strip_prefix("-Z") == Some(UNSTABLE)
}

#[cfg(test)]
#[path = "tests/libtest.rs"]
mod tests;
