use std::collections::BTreeSet;

use super::*;
use crate::fingerprint::Digest;

fn constants(lines: &[&str]) -> Constants {
  let mut constants = Constants::default();

  for line in lines {
    constants.add(line);
  }

  constants
}

/// The hash of code that refers to `@item`.
fn user_of(lines: &[&str]) -> Digest {
  let mut writer = ContentWriter::default();
  writer.line("load ptr @item", &mut constants(lines));
  writer.finish().digest
}

#[test]
fn an_anonymous_constant_counts_by_its_content() {
  let five = user_of(&["@item = private constant i64 5"]);
  let six = user_of(&["@item = private constant i64 6"]);

  assert_ne!(five, six);
}

#[test]
fn the_name_of_an_anonymous_constant_has_no_effect() {
  let mut writer = ContentWriter::default();
  let mut renamed = constants(&["@vtable.7 = private constant i64 5"]);
  writer.line("load ptr @vtable.7", &mut renamed);

  let named_item = user_of(&["@item = private constant i64 5"]);
  assert_eq!(writer.finish().digest, named_item);
}

#[test]
fn a_nested_constant_reaches_its_user() {
  let nested = |text: &str| {
    user_of(&[
      &format!("@text = private constant [2 x i8] c\"{text}\""),
      "@item = private constant <{ ptr }> <{ ptr @text }>",
    ])
  };

  assert_ne!(nested("ab"), nested("cd"));
}

const FILE: &str =
  "@alloc_1 = private unnamed_addr constant [10 x i8] c\"src/lib.rs\", align 1";

/// The value of a panic position in `FILE`, at a line of one byte.
fn position(line: &str) -> String {
  format!(
    "<{{ ptr, [16 x i8] }}> <{{ ptr @alloc_1, [16 x i8] \
     c\"\\0A\\00\\00\\00\\00\\00\\00\\00{line}\\00\\00\\00\\05\\00\\00\\00\" }}>"
  )
}

#[test]
fn a_panic_position_has_no_effect() {
  let at_line = |line: &str| {
    let position = position(line);
    let item = format!(
      "@item = private unnamed_addr constant {position}, align 8, !guid !4"
    );
    user_of(&[FILE, &item])
  };

  assert_eq!(at_line("\\0A"), at_line("\\0B"));
}

#[test]
fn a_static_with_the_layout_of_a_panic_position_counts() {
  let digest = |name: &str, linkage: &str, line: &str| {
    let position = position(line);
    let item = format!("@{name} = {linkage}constant {position}, align 8");
    constants(&[FILE, &item]).definitions()[0].digest
  };

  let name = "_RNvC3app5LIMIT";

  for linkage in ["", "local_unnamed_addr ", "internal unnamed_addr "] {
    let ten = digest(name, linkage, "\\0A");
    assert_ne!(ten, digest(name, linkage, "\\0B"), "{linkage}");
  }
}

#[test]
fn a_local_static_without_a_mangled_name_counts() {
  let with_line = |line: &str| {
    let position = position(line);
    let item = format!("@item = internal unnamed_addr constant {position}");
    user_of(&[FILE, &item])
  };

  assert_ne!(with_line("\\0A"), with_line("\\0B"));
}

#[test]
fn a_constant_that_contains_a_panic_position_counts() {
  let with_line = |line: &str| {
    let position = position(line);
    let item = format!(
      "@item = private unnamed_addr constant \
       <{{ <{{ ptr, [16 x i8] }}>, i64 }}> <{{ {position}, i64 5 }}>, align 8"
    );
    user_of(&[FILE, &item])
  };

  assert_ne!(with_line("\\0A"), with_line("\\0B"));
}

#[test]
fn a_pair_that_is_no_panic_position_counts() {
  let file = FILE.replace("src/lib.rs", "some words");

  let with_line = |line: &str| {
    let position = position(line);
    let item = format!("@item = private unnamed_addr constant {position}");
    user_of(&[&file, &item])
  };

  assert_ne!(with_line("\\0A"), with_line("\\0B"));
}

#[test]
fn a_vtable_gives_its_methods_to_its_user() {
  let mut module = constants(&[
    "@vtable.0 = private constant <{ ptr }> <{ ptr @_RNvC3app4show }>",
  ]);
  let mut writer = ContentWriter::default();
  writer.line("store ptr @vtable.0, ptr %x", &mut module);

  let references = writer.finish().references;
  assert_eq!(references, BTreeSet::from(["_RNvC3app4show".to_owned()]));
}

#[test]
fn a_constant_that_refers_to_itself_is_resolved() {
  user_of(&["@item = private constant <{ ptr }> <{ ptr @item }>"]);
}

#[test]
fn statics_are_definitions_and_anonymous_constants_are_not() {
  let mut module = constants(&[
    "@_RNvC3app5LIMIT = constant i64 5",
    "@alloc_1 = private constant i64 6",
    "@other = external global i8",
  ]);

  let definitions = module.definitions();
  assert_eq!(definitions.len(), 1);
  assert_eq!(definitions[0].symbol, "_RNvC3app5LIMIT");
  assert_eq!(definitions[0].role, Role::Silent);
}

#[test]
fn a_constructor_belongs_to_the_startup() {
  let mut module = constants(&[
    "@init = internal constant ptr @setup, section \".init_array\", align 8",
  ]);

  assert_eq!(module.definitions()[0].role, Role::Startup);
}

#[test]
fn the_globals_of_the_coverage_are_skipped() {
  let mut module = constants(&[
    "@__profc_f = private global [1 x i64] zeroinitializer, section \"x\"",
    "@llvm.used = appending global [1 x ptr] [ptr @f], section \"y\"",
  ]);

  assert!(module.definitions().is_empty());
}

#[test]
fn the_global_for_a_debugger_is_skipped() {
  let scripts = concat!(
    "@__rustc_debug_gdb_scripts_section__ = linkonce_odr unnamed_addr ",
    "constant [34 x i8] c\"\\01gdb_load_rust_pretty_printers.py\\00\", ",
    "section \".debug_gdb_scripts\", align 1",
  );

  assert!(constants(&[scripts]).definitions().is_empty());
}
