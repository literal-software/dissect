use super::*;

#[test]
fn a_search_marks_each_item_once() {
  let mut visits = Visits::new(3);
  visits.start();

  assert!(visits.mark(1));
  assert!(!visits.mark(1));
  assert!(visits.mark(2));
}

#[test]
fn a_new_search_has_no_marks() {
  let mut visits = Visits::new(2);
  visits.start();
  visits.mark(0);

  visits.start();
  assert!(visits.mark(0));
  assert!(visits.mark(1));
}

#[test]
fn the_last_search_number_starts_again_without_marks() {
  let mut visits = Visits {
    search: u32::MAX - 1,
    seen: vec![0; 2],
  };
  visits.start();
  visits.mark(0);

  visits.start();
  assert!(visits.mark(0));
  assert!(!visits.mark(0));
}
