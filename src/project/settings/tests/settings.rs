use serde_json::json;

use super::*;

fn parse(value: Value) -> Result<Settings, serde_json::Error> {
  serde_json::from_value(value)
}

#[test]
fn an_empty_table_gives_the_defaults() {
  let settings = parse(json!({})).unwrap();

  assert_eq!(settings.runner, Runner::Nextest);
  assert!(!settings.function_names);
  assert!(settings.ignore.match_path("docs/guide.md"));
  assert!(!settings.ignore.match_path("tests/data/users.json"));
}

#[test]
fn a_rule_names_files_and_tests() {
  let settings = parse(json!({
    "files": [{ "paths": ["migrations/**"], "tests": ["app::store *"] }],
  }))
  .unwrap();

  assert!(settings.files[0].paths.match_path("migrations/1/up.sql"));
  assert!(
    settings.files[0]
      .tests
      .match_name("app::store notes::saves")
  );
}

#[test]
fn an_unknown_setting_is_an_error() {
  assert!(parse(json!({ "runer": "nextest" })).is_err());
}

#[test]
fn a_pattern_with_a_syntax_error_is_an_error() {
  let error = parse(json!({ "ignore": ["a{b"] })).unwrap_err();
  assert!(error.to_string().contains("`a{b` is not a valid pattern"));
}
