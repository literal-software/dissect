use super::*;

/// A function with code and two without: a generic one, and a closure.
const RECORDS: &str = concat!(
  r#"@__covrec_C07AE0710C00C506u = linkonce_odr hidden constant <{ i64,"#,
  r#" i32, i64, i64, [9 x i8] }> <{ i64 -4577099295131384570, i32 9, i6"#,
  r#"4 -99, i64 77, [9 x i8] c"\01\01\00\01\01\04\01\00\09" }>, section"#,
  r#" "__LLVM_COV,__llvm_covfun", align 8"#,
  "\n",
  r#"@__covrec_C3F0CE2BB94E86E8 = linkonce_odr hidden constant <{ i64, "#,
  r#"i32, i64, i64, [10 x i8] }> <{ i64 -4327732554715199768, i32 10, i"#,
  r#"64 0, i64 77, [10 x i8] c"\01\01\00\01\00\AC\02\01\00\09" }>, sect"#,
  r#"ion "__LLVM_COV,__llvm_covfun", align 8"#,
  "\n",
  r#"@__covrec_DEB0EF008A5C6AC1 = linkonce_odr hidden constant <{ i64, "#,
  r#"i32, i64, i64, [11 x i8] }> <{ i64 -2400155815788123455, i32 11, i"#,
  r#"64 0, i64 77, [11 x i8] c"\01\02\01\01\05\01\00\07\01\00\09" }>, s"#,
  r#"ection "__LLVM_COV,__llvm_covfun", align 8"#,
  "\n",
);

/// The names and the files, as rustc writes them.
const COMPRESSED: &str = concat!(
  r#"@__llvm_prf_nm = private constant [51 x i8] c"61x\9C\8B\0F\F2+s6N,"#,
  r#"(0\C9\C9,Ke\8C\0F\F2\84\F2M\F3R\CBR\8B\0A\\\81B~\CE05)\A9\89)\06N"#,
  r#"\C6\F1\00\F8\B9\12\15", align 1"#,
  "\n",
  r#"@__llvm_coverage_mapping = private constant { { i32, i32, i32, i32"#,
  r#" }, [39 x i8] } { { i32, i32, i32, i32 } { i32 0, i32 39, i32 0, i"#,
  r#"32 6 }, [39 x i8] c"\03#$x\9Cc\D5/\CF/\CA\16\00\93\FA\C5E\C9\FA9\9"#,
  r#"9IzE\C5\DC fJjj\01\90\0D\00\D2D\0C\1D" }, align 8"#,
  "\n",
);

/// The names and the files with the compressed length 0.
const PLAIN: &str = concat!(
  r#"@__llvm_prf_nm = private constant [56 x i8] c"6\00_RNvC3app4live\0"#,
  r#"1_RINvC3app5neverpE\01_RNCNvC3app4dead0B3_", align 1"#,
  "\n",
  r#"@__llvm_coverage_mapping = private constant { { i32, i32, i32, i32"#,
  r#" }, [38 x i8] } { { i32, i32, i32, i32 } { i32 0, i32 38, i32 0, i"#,
  r#"32 6 }, [38 x i8] c"\03#\00\05/work\10/work/src/lib.rs\0Bsrc/deep."#,
  r#"rs" }, align 8"#,
  "\n",
);

fn found(module: &str) -> Vec<(String, String)> {
  let mut map = CoverageMap::default();

  for line in module.lines() {
    map.add(line);
  }

  let definitions = map.definitions().into_iter();
  definitions
    .map(|it| (it.symbol, it.source.unwrap().to_string()))
    .collect()
}

#[test]
fn a_function_without_code_has_its_name_and_its_line() {
  for lists in [COMPRESSED, PLAIN] {
    let expected = [
      ("_RINvC3app5neverpE", "src/lib.rs:300"),
      ("_RNCNvC3app4dead0B3_", "src/deep.rs:7"),
    ];
    let expected = expected.map(|(name, at)| (name.into(), at.into()));
    assert_eq!(found(&[RECORDS, lists].concat()), expected);
  }
}

#[test]
fn a_map_in_another_form_gives_no_function() {
  assert!(found(RECORDS).is_empty());

  let broken = PLAIN.replace("/work", "\\FF\\FF");
  assert!(found(&[RECORDS, broken.as_str()].concat()).is_empty());
}
