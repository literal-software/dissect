use super::*;

/// The line as one string, with each global in angle brackets.
fn shown(line: &str) -> String {
  tokens(line)
    .map(|token| match token {
      Token::Text(text) => String::from_utf8_lossy(text).into_owned(),
      Token::Global(name) => format!("<{name}>"),
      Token::DebugLocation => "[line]".to_owned(),
    })
    .collect()
}

#[test]
fn globals_are_split_from_the_text() {
  assert_eq!(
    shown("  call void @first(ptr @\"second one\")"),
    "  call void <first>(ptr <second one>)"
  );
}

#[test]
fn metadata_numbers_are_left_out() {
  assert_eq!(
    shown("  ret i64 %2, !dbg !213, !noundef !12"),
    shown("  ret i64 %2, !dbg !7, !noundef !3")
  );
}

#[test]
fn a_debug_location_is_one_token() {
  assert_eq!(shown("  ret void, !dbg !213"), "  ret void, [line]");
  assert_eq!(shown("c\", !dbg !1\""), "c\", !dbg !1\"");
}

#[test]
fn attribute_groups_are_left_out() {
  assert_eq!(shown("call i64 @f() #12"), shown("call i64 @f() #3"));
}

#[test]
fn comments_are_left_out() {
  assert_eq!(shown("bb3:   ; preds = %bb1, %bb2"), "bb3:   ");
}

#[test]
fn strings_keep_their_special_characters() {
  let line = r#"[9 x i8] c"a;b!1@c#2""#;
  assert_eq!(shown(line), line);
}

#[test]
fn an_unclosed_string_ends_with_the_line() {
  assert_eq!(shown("c\"open"), "c\"open");
  assert_eq!(shown("@\"open"), "<open>");
}

#[test]
fn a_lone_marker_is_no_error() {
  assert_eq!(shown("a # b"), "a # b");
  assert_eq!(shown("@"), "<>");
}
