//! One function for each command.

mod inspect;
mod run;
mod split;

pub use inspect::{explain, status};
pub use run::{record, run};
pub use split::{chunk, merge, plan};
