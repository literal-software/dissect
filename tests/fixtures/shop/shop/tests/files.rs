#[test]
fn prices() {
  let text = std::fs::read_to_string("data/prices.txt").unwrap();
  assert_eq!(text.trim(), "tea 3");
}
