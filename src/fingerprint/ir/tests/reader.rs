use super::*;
use crate::fingerprint::Digest;

const MODULE: &str = r#"
@alloc_1 = private constant [5 x i8] c"hello"
define i64 @_RNvC3app6capped(i64 %x) #1 !dbg !7 {
start:
  %0 = atomicrmw add ptr @__profc__RNvC3app6capped, i64 1 monotonic, !dbg !8
    #dbg_declare(ptr %x, !9, !DIExpression(), !8)
  %1 = icmp ugt i64 %x, 5, !dbg !8
  call void @_RNvC3app4show(ptr @alloc_1), !dbg !8
  ret i64 %x
}

define internal void @_RNvC3app4show(ptr %x) {
  ret void
}
!4 = !DIFile(filename: "src/lib.rs", directory: "/work")
!7 = distinct !DISubprogram(name: "capped", linkageName: "_RNvC3app6capped", file: !4, line: 88)
"#;

fn definitions(text: &str) -> Vec<Definition> {
  read(text.as_bytes()).unwrap()
}

fn digest_of(text: &str, symbol: &str) -> Digest {
  let found = definitions(text).into_iter().find(|it| it.symbol == symbol);
  found.unwrap().digest
}

#[test]
fn each_function_has_its_role_and_references() {
  let found = definitions(MODULE);

  assert_eq!(found[0].symbol, "_RNvC3app6capped");
  assert_eq!(found[0].role, Role::Counted);
  assert_eq!(found[0].references, ["_RNvC3app4show"]);
  assert_eq!(found[1].role, Role::Silent);
}

#[test]
fn a_function_knows_its_source_line() {
  let source = definitions(MODULE)[0].source.clone().unwrap();
  assert_eq!(source.to_string(), "src/lib.rs:88");
}

#[test]
fn a_function_has_the_same_digest_without_debug_information() {
  let lines = MODULE.lines().filter(|it| !it.contains("#dbg_"));
  let without: Vec<_> = lines
    .map(|line| line.replace(", !dbg !8", "").replace(" !dbg !7", ""))
    .collect();
  let capped = "_RNvC3app6capped";

  assert_eq!(
    digest_of(&without.join("\n"), capped),
    digest_of(MODULE, capped)
  );
}

#[test]
fn a_changed_value_changes_only_its_function() {
  let edited = MODULE.replace("%x, 5", "%x, 6");
  let capped = "_RNvC3app6capped";
  let show = "_RNvC3app4show";

  assert_ne!(digest_of(MODULE, capped), digest_of(&edited, capped));
  assert_eq!(digest_of(MODULE, show), digest_of(&edited, show));
}

#[test]
fn a_changed_string_changes_its_user() {
  let edited = MODULE.replace("hello", "howdy");
  let capped = "_RNvC3app6capped";

  assert_ne!(digest_of(MODULE, capped), digest_of(&edited, capped));
}

#[test]
fn moved_code_keeps_its_digest() {
  let moved = MODULE.replace("!8", "!31").replace("line: 88", "line: 90");
  let capped = "_RNvC3app6capped";

  assert_eq!(digest_of(MODULE, capped), digest_of(&moved, capped));
}

#[test]
fn the_linkage_has_no_effect() {
  let moved = MODULE.replace("define internal", "define hidden");
  let show = "_RNvC3app4show";

  assert_eq!(digest_of(MODULE, show), digest_of(&moved, show));
}

#[test]
fn another_hash_of_the_crate_has_no_effect() {
  let build = |hash: &str| {
    let text = MODULE.replace("C3app", &format!("Cs{hash}_3app"));
    digest_of(&text, &format!("_RNvCs{hash}_3app6capped"))
  };

  assert_eq!(build("1aB"), build("9xY"));
}

#[test]
fn the_entry_point_of_a_test_program_is_left_out() {
  let entry =
    "define void @main() {\n  call void @_R4test16test_main_static()\n}\n";
  assert!(definitions(entry).is_empty());
}

#[test]
fn module_assembly_belongs_to_the_startup() {
  let found = definitions("module asm \".globl start\"\n");
  assert_eq!(found[0].role, Role::Startup);
}
