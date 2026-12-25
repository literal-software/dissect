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
fn a_file_of_an_older_version_is_an_empty_record() {
  let folder = tempfile::tempdir().unwrap();
  let path = folder.path().join("record");
  storage::write(&path, &(WITHOUT_TIME - 1)).unwrap();
  assert!(read(&path).unwrap().is_empty());
}

#[test]
fn a_file_of_a_newer_version_is_unusable() {
  let folder = tempfile::tempdir().unwrap();
  let path = folder.path().join("record");
  storage::write(&path, &(FORMAT + 1)).unwrap();

  let error = read(&path).unwrap_err();
  assert!(is_unusable(&error));
  assert!(
    error.to_string().contains("from a newer version"),
    "{error}"
  );
  assert!(Record::read(&path).unwrap().is_empty());
}

#[test]
fn an_entry_without_its_files_is_damaged() {
  let folder = tempfile::tempdir().unwrap();
  let path = folder.path().join("record");
  let passed = StoredPassed {
    steps: Vec::new(),
    files: 0,
    startup: Digest::of(""),
  };

  let mut content = Content::pack(&Record::default());
  content.tests.push(StoredEntry {
    test: TestId::new("app", "one"),
    millis: 1,
    passed: Some(passed),
  });
  let compile_millis = 0;
  let stored = Stored {
    content,
    compile_millis,
  };
  storage::write(&path, &stored).unwrap();

  assert!(read(&path).unwrap_err().is::<Damaged>());
  assert!(Record::read(&path).unwrap().is_empty());
}
