//! A crate from outside the workspace.

pub fn rounded(weight: u32) -> u32 {
  weight.next_multiple_of(1)
}
