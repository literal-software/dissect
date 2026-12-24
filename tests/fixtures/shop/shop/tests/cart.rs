use shop::cart::{Cart, Item, greeting, largest};

fn item(price: u32) -> Item {
  Item { label: "tea".to_owned(), price }
}

#[test]
fn total() {
  let mut cart = Cart::default();
  cart.add(item(3));
  assert_eq!(cart.total(), 3);
}

#[test]
fn limit() {
  let mut cart = Cart::default();
  assert!((0..3).all(|_| cart.add(item(1))));
  assert!(!cart.add(item(1)));
}

#[test]
fn discount() {
  assert_eq!(Cart::default().discount(), 0);
}

#[test]
fn largest_number() {
  assert_eq!(largest(&[1, 7, 2]), 7);
}

#[test]
fn greets() {
  assert_eq!(greeting(), "Hello");
}
