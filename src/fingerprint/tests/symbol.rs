use super::*;

const CAPPED: &str = "_RNvCshg4jqmmZfJr_6sample6capped";
const DEBUG: &str =
  "_RNvXCshg4jqmmZfJr_6sampleNtB2_4NoteNtNtCsjSAAZcmtVt9_4core3fmt5Debug3fmt";

#[test]
fn normalize_removes_each_crate_disambiguator() {
  assert_eq!(normalize(CAPPED), "_RNvC6sample6capped");
  assert_eq!(
    normalize(DEBUG),
    "_RNvXC6sampleNtB2_4NoteNtNtC4core3fmt5Debug3fmt"
  );
}

#[test]
fn normalize_gives_one_name_to_two_builds_of_a_crate() {
  let other = CAPPED.replace("hg4jqmmZfJr", "9isWfN754SA");

  assert_ne!(CAPPED, other);
  assert_eq!(normalize(CAPPED), normalize(&other));
}

#[test]
fn normalize_accepts_a_disambiguator_that_contains_the_marker() {
  let name = normalize("_RNvCs7CsCs2k_4core3add");
  assert_eq!(name, "_RNvC4core3add");
}

#[test]
fn normalize_keeps_names_that_are_not_rust_names() {
  assert_eq!(normalize("memcpy"), "memcpy");
  assert_eq!(normalize("libCsomething_9"), "libCsomething_9");
}

#[test]
fn home_crate_is_the_first_crate_of_the_path() {
  assert_eq!(home_crate(CAPPED), Some("sample"));
  assert_eq!(home_crate(DEBUG), Some("sample"));
  assert_eq!(home_crate("memcpy"), None);
}

#[test]
fn readable_shows_the_path_without_hashes() {
  assert_eq!(readable(CAPPED), "sample::capped");
}

#[test]
fn roots_are_the_crates_that_can_hold_the_code() {
  assert_eq!(roots(CAPPED), ["sample"]);
  assert_eq!(roots(DEBUG), ["sample", "core"]);
  assert_eq!(roots("memcpy"), [""; 0]);
}

#[test]
fn roots_reads_the_older_names_too() {
  let name = "_ZN47_$LT$log..Level$u20$as$u20$core..fmt..Debug$GT$3fmt\
              17h0123456789abcdefE";
  assert_eq!(roots(name), ["log", "core"]);
}
