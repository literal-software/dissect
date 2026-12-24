use super::*;

const USED: &str = "0123456789abcdef";
const OLD: &str = "fedcba9876543210";

/// The entries that stay out of a folder with one used and one old build of
/// `serde`, under these names.
fn found(names: &[String]) -> Vec<String> {
  let folder = tempfile::tempdir().unwrap();

  for name in names {
    fs::create_dir_all(folder.path().join(name)).unwrap();
  }

  let is_unused =
    |name: &str, identity: &str| name.ends_with("serde") && identity != USED;
  let mut found: Vec<_> = unused(folder.path(), &is_unused)
    .unwrap()
    .iter()
    .map(|it| crate::project::relative(folder.path(), it))
    .collect();

  found.sort_unstable();
  found
}

#[test]
fn an_old_crate_is_found_in_the_folders_of_each_cargo() {
  let names = [
    format!("serde-{USED}.d"),
    format!("libserde-{OLD}.rlib"),
    format!("serde/{USED}"),
    format!("serde/{OLD}"),
  ];

  assert_eq!(
    found(&names),
    [format!("libserde-{OLD}.rlib"), format!("serde/{OLD}")]
  );
}

#[test]
fn an_entry_without_an_identity_stays() {
  assert!(found(&["serde".into(), "serde-derive/out".into()]).is_empty());
}

#[test]
fn a_path_gives_the_identities_in_it() {
  let path = format!("/target/debug/build/serde/{USED}/out/libserde.rlib");
  assert_eq!(identities(&path).collect::<Vec<_>>(), [USED]);

  let path = format!("/target/debug/deps/libserde-{USED}.rlib");
  assert_eq!(identities(&path).collect::<Vec<_>>(), [USED]);
}
