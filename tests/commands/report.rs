//! Asks the record for the slowest tests and the most used functions.

use serde_json::Value;

use crate::support::Project;

const HEADING: &str = "shop::receipt::heading";

fn json(project: &Project, arguments: &[&str]) -> Value {
  serde_json::from_str(&project.succeed(arguments)).unwrap()
}

fn list<'a>(json: &'a Value, name: &str) -> &'a [Value] {
  json[name].as_array().unwrap()
}

fn number(json: &Value, name: &str) -> u64 {
  json[name].as_u64().unwrap()
}

/// The names in the order of the JSON, as the text shows them.
fn names(json: &Value) -> Vec<String> {
  let text = |it: &Value| it.as_str().unwrap().to_owned();
  let tests = list(json, "tests").iter();
  let tests =
    tests.map(|it| format!("{} {}", text(&it["program"]), text(&it["name"])));
  let functions = list(json, "functions").iter();
  tests.chain(functions.map(|it| text(&it["name"]))).collect()
}

/// The text has the order of the JSON.
fn check_order(project: &Project) {
  let json = json(project, &["report", "--json"]);
  let text = project.succeed(&["report", "--top", "10000"]);
  let lines: Vec<_> = text.lines().filter(|it| it.starts_with("  ")).collect();
  let names = names(&json);

  assert_eq!(lines.len(), names.len(), "order: {text}");

  for (line, name) in lines.iter().zip(&names) {
    let is_same = line.ends_with(&format!("  {name}"));
    assert!(is_same, "order: {line} is not {name}");
  }
}

/// The lists start with the largest numbers.
fn check_numbers(project: &Project) {
  let json = json(project, &["report", "--json"]);
  let (tests, functions) = (list(&json, "tests"), list(&json, "functions"));

  assert!(number(&json, "total") >= 18, "numbers: {json}");
  assert_eq!(json["failed"], 0, "numbers: failed tests");
  assert_eq!(
    tests.len() as u64,
    number(&json, "total"),
    "numbers: listed tests"
  );
  assert!(
    tests.is_sorted_by_key(|it| u64::MAX - number(it, "millis")),
    "numbers: order of the tests"
  );
  assert!(
    functions.is_sorted_by_key(|it| u64::MAX - number(it, "tests")),
    "numbers: order of the functions"
  );

  let sum: u64 = tests.iter().map(|it| number(it, "millis")).sum();
  assert_eq!(number(&json, "millis"), sum, "numbers: sum of the times");
}

/// A function has as many tests as the lookup lists.
fn check_functions(project: &Project) {
  let report = json(project, &["report", "--json"]);
  let lookup = json(project, &["tests", "", "--json"]);
  let functions = list(&report, "functions");

  assert_eq!(
    functions.len(),
    list(&lookup, "functions").len(),
    "functions: number of functions"
  );

  for found in list(&lookup, "functions") {
    let mut functions = functions.iter();
    let function = functions.find(|it| it["name"] == found["name"]).unwrap();
    let tests = list(found, "tests").len();
    assert_eq!(
      number(function, "tests"),
      tests as u64,
      "functions: {function}"
    );
  }

  let heading = functions.iter().find(|it| it["name"] == HEADING).unwrap();
  assert!(number(heading, "tests") >= 2, "functions: {heading}");
}

/// A limit leaves out the rest.
fn check_limit(project: &Project) {
  let total = number(&json(project, &["report", "--json"]), "total");
  let text = project.succeed(&["report", "--top", "1"]);
  let lines: Vec<_> = text.lines().collect();

  assert_eq!(lines.len(), 7, "limit: {text}");
  assert_eq!(lines[0], "Slowest tests", "limit: {text}");
  assert_eq!(
    lines[2],
    format!("  and {} more tests", total - 1),
    "limit: {text}"
  );
  assert_eq!(
    lines[3], "Functions that the most tests ran",
    "limit: {text}"
  );
  assert!(lines[5].ends_with(" more functions"), "limit: {text}");
  assert!(
    lines[6].starts_with(&format!("{total} tests, ")),
    "limit: {text}"
  );
}

#[test]
fn a_report_has_the_numbers_of_the_record() {
  let project = Project::recorded();

  check_order(&project);
  check_numbers(&project);
  check_functions(&project);
  check_limit(&project);
}

#[test]
fn a_failed_test_has_a_time_and_a_mark() {
  let project = Project::recorded();
  let source = "shop/src/cart.rs";
  project.edit(source, "price).sum()", "price).sum::<u32>() + 1");
  assert!(!project.dissect(&["run"]).status.success());

  let text = project.succeed(&["report", "--top", "10000"]);
  assert!(text.contains("  shop::cart total (failed)\n"), "{text}");
  assert!(text.contains(" tests, "), "{text}");

  let last = "1 test has no recorded functions, because it failed\n";
  assert!(text.ends_with(last), "{text}");
}

#[test]
fn a_record_of_cargo_test_lists_whole_programs() {
  let project = Project::new();
  project.succeed(&["run", "--runner", "cargo-test"]);

  let text = project.succeed(&["report"]);
  assert!(text.starts_with("Slowest test programs\n"), "{text}");
  assert!(text.contains("  shop::receipt *\n"), "{text}");
  assert!(!text.contains("shop::receipt heading"), "{text}");
}

#[test]
fn a_project_without_a_record_names_the_command_that_makes_one() {
  let project = Project::new();
  let expected = "No record exists yet. `cargo dissect run` makes one\n";
  assert_eq!(project.succeed(&["report"]), expected);
  assert!(!project.path("target/dissect").exists());
}

#[test]
fn a_report_builds_nothing() {
  let project = Project::recorded();
  let before = project.built_files();

  // This code does not compile.
  project.edit("shop/src/cart.rs", "price).sum()", "price).sum(");
  let text = project.succeed(&["report"]);

  assert!(text.contains(" tests, "), "{text}");
  assert_eq!(project.built_files(), before);
}
