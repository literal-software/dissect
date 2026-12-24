use super::*;

const FILE: &str = "\
/work/target/app.d: src/lib.rs src/my\\ notes.txt /work/build/made.rs

src/lib.rs:
src/my\\ notes.txt:
/work/build/made.rs:

# env-dep:CARGO_PKG_NAME=app:
";

#[test]
fn each_source_is_found_once() {
  assert_eq!(
    sources(FILE, Path::new("/work")),
    ["src/lib.rs", "src/my notes.txt", "build/made.rs"]
  );
}
