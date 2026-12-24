pub trait Carrier {
  fn price(&self, weight: u32) -> u32;

  fn days(&self) -> u32 {
    3
  }
}

pub struct Post;

pub struct Courier;

impl Carrier for Post {
  fn price(&self, weight: u32) -> u32 {
    2 + units::rounded(weight)
  }
}

impl Carrier for Courier {
  fn price(&self, weight: u32) -> u32 {
    9 + weight
  }
}

pub fn quote(carrier: &dyn Carrier, weight: u32) -> u32 {
  carrier.price(weight)
}
