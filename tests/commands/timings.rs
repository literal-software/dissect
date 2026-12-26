//! Prints the time of each phase of a command.

use std::process::Output;

use crate::support::Project;

const TITLE: &str = "Time of each phase:";

/// The phases of a command that reads the project.
const OPEN: [&str; 5] = [
  "read the workspace",
  "read the record",
  "read the environment",
  "read the dependencies",
  "read the project files",
];

/// The phases of a command that also builds and selects the tests.
const ANALYSIS: [&str; 7] = [
  "read the source files",
  "build with Cargo",
  "read the summaries",
  "make the index",
  "list the tests",
  "find the named files",
  "select the tests",
];

const END: [&str; 2] = ["other", "total"];

fn errors(output: &Output) -> &str {
  std::str::from_utf8(&output.stderr).unwrap()
}

/// The names in the table, which is the last text on stderr. Each line must
/// have a time in seconds.
fn phases(output: &Output) -> Vec<&str> {
  let (_, table) = errors(output).split_once(TITLE).unwrap();
  let lines = table.trim_start().lines();

  lines
    .take_while(|line| !line.starts_with("error:"))
    .map(|line| {
      let (name, time) = line.trim().rsplit_once("  ").unwrap();
      let seconds = time.trim().strip_suffix(" s").unwrap();
      assert!(seconds.parse::<f64>().unwrap() >= 0.0, "{line}");
      name.trim()
    })
    .collect()
}

#[test]
fn the_timings_go_to_stderr_and_leave_stdout_as_it_is() {
  let project = Project::new();
  let plain = project.dissect(&["status", "--json"]);
  assert!(!errors(&plain).contains(TITLE));

  let timed = project.dissect(&["status", "--json", "--timings"]);
  assert!(timed.status.success());
  assert_eq!(timed.stdout, plain.stdout);
  assert_eq!(phases(&timed), [&OPEN[..], &ANALYSIS, &END].concat());
}

#[test]
fn each_end_of_a_run_has_timings() {
  let project = Project::new();
  let run = ["run", "--timings"];

  let checked = [&OPEN[..], &["look for a change"]].concat();
  let tested = ["run the tests", "write the record"];
  let all = [&checked[..], &ANALYSIS, &tested, &END].concat();
  assert_eq!(phases(&project.dissect(&run)), all);

  // Nothing changed, so the run ends before the build.
  let settled = project.dissect(&run);
  assert_eq!(phases(&settled), [&checked[..], &END].concat());

  project.edit("shop/src/cart.rs", "price).sum()", "price).total()");
  let failed = project.dissect(&run);
  assert!(!failed.status.success());
  assert_eq!(
    phases(&failed),
    [&checked[..], &ANALYSIS[..2], &END].concat()
  );
  assert_eq!(
    errors(&failed).lines().last(),
    Some("error: the tests do not compile")
  );
}
