use super::*;

#[test]
fn a_value_survives_a_round_trip() {
  let folder = tempfile::tempdir().unwrap();
  let path = folder.path().join("deep/value");
  let value = vec![("one".to_owned(), 1), ("two".to_owned(), 2)];

  write(&path, &value).unwrap();
  assert_eq!(read::<Vec<(String, i32)>>(&path).unwrap(), value);
}

#[test]
fn a_damaged_file_is_an_error_that_names_the_file() {
  let folder = tempfile::tempdir().unwrap();
  let path = folder.path().join("value");
  fs::write(&path, [255; 40]).unwrap();

  let error = read::<Vec<String>>(&path).unwrap_err();
  assert!(error.to_string().contains("value is damaged"));
  assert!(error.is::<Damaged>());
}

#[test]
fn a_path_that_cannot_be_read_is_not_damaged() {
  let folder = tempfile::tempdir().unwrap();
  let error = read::<Vec<String>>(folder.path()).unwrap_err();
  assert!(error.to_string().starts_with("cannot read"), "{error}");
  assert!(!error.is::<Damaged>());
}
