use super::*;
use crate::fingerprint::{Definition, Digest, Role};

fn summary() -> Summary {
  let definition = Definition {
    symbol: "a".to_owned(),
    digest: Digest::of("a"),
    references: vec!["b".to_owned()],
    role: Role::Counted,
    source: None,
  };

  Summary::new("app".to_owned(), &[definition], vec!["a.rs".to_owned()], 7)
}

#[test]
fn a_summary_is_read_as_it_was_written() {
  let folder = tempfile::tempdir().unwrap();
  write(folder.path(), "app-1", &summary()).unwrap();

  assert_eq!(read_all(folder.path()).unwrap(), [summary()]);
}

#[test]
fn a_file_of_another_kind_in_the_folder_is_left_out() {
  let folder = tempfile::tempdir().unwrap();
  fs::write(folder.path().join("environment"), "x").unwrap();

  assert!(read_all(folder.path()).unwrap().is_empty());
}

#[test]
fn a_summary_with_a_number_that_names_nothing_is_an_error() {
  let folder = tempfile::tempdir().unwrap();
  let path = folder.path().join("app-1.summary");
  let unit = "app".to_owned();
  let no_names = (unit, Vec::<String>::new(), 0_u64, ("", [0_u32; 0]));
  let item = (0_u32, Digest::of("a"), Role::Silent, None::<()>, 0_u32);
  let damaged = (no_names, ("", [0_u32; 0]), [item], [0_u32; 0]);
  storage::write(&path, &damaged).unwrap();

  let error = read_all(folder.path()).unwrap_err();
  assert!(format!("{error:#}").contains("is damaged"), "{error:#}");
}
