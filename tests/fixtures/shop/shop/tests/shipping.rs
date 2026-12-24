use shop::shipping::{Carrier, Courier, Post, quote};

#[test]
fn post() {
  assert_eq!(quote(&Post, 1), 3);
}

#[test]
fn courier() {
  assert_eq!(quote(&Courier, 1), 10);
}

#[test]
fn post_days() {
  assert_eq!(Post.days(), 3);
}

#[test]
fn courier_days() {
  assert_eq!(Courier.days(), 3);
}
