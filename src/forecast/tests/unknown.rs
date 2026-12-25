use super::*;

#[test]
fn each_kind_of_test_attribute_counts() {
  for line in [
    "#[test]",
    "  #[tokio::test]",
    "#[tokio::test(flavor = \"multi_thread\")]",
    "#[rstest]",
    "#[test_case(1, 2)]",
  ] {
    assert!(is_test(line), "{line}");
  }
}

#[test]
fn other_lines_do_not_count() {
  for line in ["#[cfg(test)]", "fn test() {}", "// #[test]", "#[test_only]"] {
    assert!(!is_test(line), "{line}");
  }
}

#[test]
fn only_rust_files_count() {
  let folder = tempfile::tempdir().unwrap();
  std::fs::write(folder.path().join("a.rs"), "#[test]\nfn a() {}\n").unwrap();
  std::fs::write(folder.path().join("a.md"), "#[test]\n").unwrap();

  let files = ["a.rs", "a.md", "missing.rs"].into_iter();
  assert_eq!(count_tests(folder.path(), files), 1);
}
