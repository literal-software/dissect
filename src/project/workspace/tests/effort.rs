use std::fs;

use super::*;

#[test]
fn a_program_has_its_file_and_its_modules() {
  let folder = tempfile::tempdir().unwrap();
  let path = |file: &str| folder.path().join(file);
  fs::create_dir_all(path("api")).unwrap();
  fs::create_dir_all(path("jobs")).unwrap();

  let sizes = [
    ("api.rs", 10),
    ("api/users.rs", 200),
    ("api/data.json", 4_000),
    ("jobs/main.rs", 30),
    ("jobs/queue.rs", 500),
    ("other.rs", 9_000),
  ];

  for (file, length) in sizes {
    fs::write(path(file), "a".repeat(length)).unwrap();
  }

  assert_eq!(source(&path("api.rs")), 210);
  assert_eq!(source(&path("jobs/main.rs")), 530);
}
