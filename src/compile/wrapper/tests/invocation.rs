use super::*;

fn parse(line: &str) -> Option<Invocation> {
  let arguments: Vec<_> = line.split(' ').map(OsString::from).collect();
  Invocation::parse(&arguments)
}

#[test]
fn a_library_is_test_code() {
  let call = parse(
    "--crate-name app --crate-type lib --emit=dep-info,metadata,link \
     -C extra-filename=-1a2b --out-dir /t/deps",
  )
  .unwrap();

  assert!(call.makes_test_code());
  assert_eq!(call.dependency_file(), PathBuf::from("/t/deps/app-1a2b.d"));
}

#[test]
fn a_check_a_macro_and_a_build_script_are_not_test_code() {
  let calls = [
    "--crate-name app --emit=dep-info,metadata",
    "--crate-name app --crate-type proc-macro --emit=dep-info,link",
    "--crate-name build_script_build --emit=dep-info,link",
  ];

  for call in calls {
    assert!(!parse(call).unwrap().makes_test_code(), "{call}");
  }
}

#[test]
fn the_profile_sets_the_optimization_and_the_debug_information() {
  let normal = parse("--crate-name app -C debuginfo=2").unwrap();
  assert!(normal.has_debug_information() && !normal.is_optimized());

  let release = parse("--crate-name app -C opt-level=3").unwrap();
  assert!(release.is_optimized() && !release.has_debug_information());

  let none = parse("--crate-name app -C opt-level=0 -C debuginfo=0").unwrap();
  assert!(!none.is_optimized() && !none.has_debug_information());
}

#[test]
fn a_question_compiles_nothing() {
  assert_eq!(parse("-vV"), None);
  assert_eq!(parse("- --crate-name ___ --print=file-names"), None);
}

#[test]
fn the_same_crate_in_two_folders_has_two_names() {
  let one = parse("--crate-name app --out-dir /t/a").unwrap();
  let other = parse("--crate-name app --out-dir /t/b").unwrap();

  assert_ne!(one.unique_name(), other.unique_name());
}
