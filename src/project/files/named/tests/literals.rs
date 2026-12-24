use super::*;

#[test]
fn a_string_ends_at_its_own_quote() {
  assert_eq!(
    literals(r#"read("a.txt"); read("b.txt")"#),
    ["a.txt", "b.txt"]
  );
  assert_eq!(
    literals(r#"("a\"b", "c\\", "d")"#),
    [r#"a\"b"#, r"c\\", "d"]
  );
}

#[test]
fn a_raw_string_ends_at_its_hashes() {
  let text = r##"(r"a\", r#"b"c"#, br#"d"#, b"e", r#type, "f")"##;
  assert_eq!(literals(text), [r"a\", "b\"c", "d", "e", "f"]);
}

#[test]
fn a_name_that_ends_in_r_starts_no_raw_string() {
  assert_eq!(literals(r#"writer"a\"b""#), [r#"a\"b"#]);
}

#[test]
fn a_comment_has_no_strings() {
  let text = "// \"a\"\n/* \"b\" /* \"c\" */ \"d\" */ \"e\" /// \"f\"";
  assert_eq!(literals(text), ["e"]);
}

#[test]
fn a_quote_can_be_a_character_or_a_lifetime() {
  let text = r#"('"', '\'', '\\', '\u{1F600}', '→', &'a str, 'x: "b")"#;
  assert_eq!(literals(text), ["b"]);
}

#[test]
fn a_text_without_an_end_is_no_error() {
  for text in ["\"a", "'", "'\\", "/* a", "r#\"a", "r"] {
    assert!(literals(text).is_empty(), "{text}");
  }
}
