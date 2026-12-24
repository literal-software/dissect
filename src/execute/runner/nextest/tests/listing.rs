use super::*;

const LIST: &str = r#"{
  "test-count": 2,
  "rust-suites": {
    "app::api": {
      "testcases": {
        "saves": {
          "kind": "test",
          "ignored": false,
          "filter-match": { "status": "matches" }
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

#[test]
fn a_test_that_nextest_leaves_out_is_not_active() {
  let listing: Listing = serde_json::from_str(LIST).unwrap();
  let tests = listing.tests();
  let active: Vec<_> = tests.active.iter().map(|it| &it.name).collect();

  assert_eq!(tests.all.len(), 2);
  assert_eq!(active, ["saves"]);
}
