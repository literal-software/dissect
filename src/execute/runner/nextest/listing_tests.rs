use super::*;

const LIST: &str = r#"{
  "test-count": 3,
  "rust-suites": {
    "app::api": {
      "testcases": {
        "saves": {
          "kind": "test",
          "ignored": false,
          "filter-match": { "status": "matches" }
        },
        "slow": {
          "kind": "test",
          "ignored": true,
          "filter-match": { "status": "mismatch", "reason": "ignored" }
        },
        "left_out": {
          "kind": "test",
          "ignored": false,
          "filter-match": { "status": "mismatch", "reason": "default-filter" }
        }
      }
    }
  }
}"#;

fn active(include_ignored: bool) -> Vec<String> {
  let listing: Listing = serde_json::from_str(LIST).unwrap();
  let tests = listing.tests(include_ignored);

  assert_eq!(tests.all.len(), 3);
  tests.active.into_iter().map(|test| test.name).collect()
}

#[test]
fn an_ignored_test_is_active_only_on_request() {
  assert_eq!(active(false), ["saves"]);
  assert_eq!(active(true), ["saves", "slow"]);
}
