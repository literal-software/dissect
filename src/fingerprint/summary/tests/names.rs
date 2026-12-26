use super::*;

fn names(all: &[&str]) -> Names {
  let mut names = Names::default();

  for name in all {
    names.push(name);
  }

  names
}

#[test]
fn a_name_has_the_number_of_its_place() {
  let mut names = Names::default();

  assert_eq!(names.push("first"), 0);
  assert_eq!(names.push(""), 1);
  assert_eq!(names.push("third"), 2);
  assert_eq!(names.len(), 3);
}

#[test]
fn each_name_is_read_back() {
  let names = names(&["_RNvC3app4show", "", "größe"]);

  assert_eq!(names.get(0), "_RNvC3app4show");
  assert_eq!(names.get(1), "");
  assert_eq!(names.get(2), "größe");
}

#[test]
fn names_that_were_pushed_are_sound() {
  assert!(Names::default().is_sound());
  assert!(names(&["a", "", "größe"]).is_sound());
}

#[test]
fn ends_outside_the_text_are_not_sound() {
  let past_the_end = Names {
    text: "ab".to_owned(),
    ends: vec![1, 3],
  };
  let short = Names {
    text: "ab".to_owned(),
    ends: vec![1],
  };
  let falling = Names {
    text: "ab".to_owned(),
    ends: vec![2, 1, 2],
  };
  let inside_a_character = Names {
    text: "ö".to_owned(),
    ends: vec![1, 2],
  };

  assert!(!past_the_end.is_sound());
  assert!(!short.is_sound());
  assert!(!falling.is_sound());
  assert!(!inside_a_character.is_sound());
}
