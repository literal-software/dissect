use super::*;

#[test]
fn a_file_without_the_time_of_the_compiler_is_readable() {
  let folder = tempfile::tempdir().unwrap();
  let path = folder.path().join("record");
  let mut record = Record::default();
  record.sources.insert("src/lib.rs".to_owned());

  let mut content = Content::pack(&record);
  content.format = WITHOUT_TIME;
  storage::write(&path, &content).unwrap();

  let read = read(&path).unwrap();
  assert_eq!(read.sources, record.sources);
  assert_eq!(read.compile_millis, 0);
}

#[test]
fn a_file_of_another_version_is_an_empty_record() {
  let folder = tempfile::tempdir().unwrap();
  let path = folder.path().join("record");
  storage::write(&path, &(FORMAT + 1)).unwrap();
  assert!(read(&path).unwrap().is_empty());
}
