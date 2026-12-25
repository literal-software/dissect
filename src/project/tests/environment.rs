use super::*;

fn environment(parts: &[(&str, &str)]) -> Environment {
  let owned = parts
    .iter()
    .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()));
  Environment(owned.collect())
}

#[test]
fn changes_names_each_part_that_differs() {
  let before = environment(&[("a", "1"), ("b", "1"), ("c", "1")]);
  let after = environment(&[("a", "1"), ("b", "2"), ("d", "1")]);

  assert_eq!(before.changes(&after), ["b", "c", "d"]);
  assert!(before.changes(&before).is_empty());
}

#[test]
fn the_digest_covers_names_and_values() {
  let one = environment(&[("a", "bc")]).digest();
  let other = environment(&[("ab", "c")]).digest();

  assert_ne!(one, other);
}

#[test]
fn the_compiler_names_its_host() {
  assert!(host().unwrap().contains('-'));
}

#[test]
fn a_folder_digest_covers_names_and_contents() {
  let folder = tempfile::tempdir().unwrap();
  let digest = || folder_digest(folder.path()).unwrap();

  std::fs::write(folder.path().join("a.rs"), "one").unwrap();
  let first = digest();
  std::fs::write(folder.path().join("a.rs"), "two").unwrap();
  let edited = digest();
  std::fs::rename(folder.path().join("a.rs"), folder.path().join("b.rs"))
    .unwrap();

  assert_ne!(first, edited);
  assert_ne!(edited, digest());
}

#[test]
fn the_compiler_gives_one_answer_for_the_whole_process() {
  let first = compiler().unwrap();

  assert!(first.contains("host: "));
  assert_eq!(compiler().unwrap(), first);
  assert!(first.contains(&host().unwrap()));
}
