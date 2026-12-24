use std::ffi::OsString;
use std::path::Path;

use tempfile::TempDir;

use super::*;

fn write(folder: &TempDir, name: &str, function: &str) {
  let text = format!("define void @{function}() {{\n  ret void\n}}\n");
  fs::write(folder.path().join(name), text).unwrap();
}

fn files(folder: &Path) -> IrFiles {
  let folder = folder.to_str().unwrap();
  let line = ["--crate-name", "app", "--out-dir", folder];
  let extra = ["-C", "extra-filename=-1a"];
  let arguments: Vec<_> = line.iter().chain(&extra).collect();
  let arguments: Vec<_> = arguments.iter().map(OsString::from).collect();
  IrFiles::new(&Invocation::parse(&arguments).unwrap()).unwrap()
}

#[test]
fn the_units_of_a_crate_are_read_together() {
  let folder = tempfile::tempdir().unwrap();
  let files = files(folder.path());

  write(&folder, "app-1a.app.2f-cgu.0.rcgu.ll", "one");
  write(&folder, "app-1a.app.2f-cgu.1.rcgu.ll", "two");
  write(&folder, "app-1ab.ll", "another_crate");

  let found = files.definitions().unwrap();
  let names: Vec<_> = found.iter().map(|it| it.symbol.as_str()).collect();
  assert_eq!(names, ["one", "two"]);
}

#[test]
fn no_file_stays_behind() {
  let folder = tempfile::tempdir().unwrap();
  write(
    &folder,
    "app-1a.old-cgu.0.rcgu.ll",
    "left_by_a_stopped_build",
  );

  let files = files(folder.path());
  assert!(files.definitions().unwrap().is_empty());

  write(&folder, "app-1a.ll", "one");
  drop(files);
  assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
}
