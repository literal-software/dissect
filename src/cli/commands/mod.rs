//! One function for each command.

mod exit;
mod explain;
mod lookup;
mod overview;
mod prepare;
mod report;
mod run;
mod split;
mod status;
mod untested;

pub(super) use explain::explain;
pub(super) use lookup::lookup;
pub(super) use prepare::{choose_machines, compile, libraries};
pub(super) use report::report;
pub(super) use run::{record, run};
pub(super) use split::{chunk, merge, plan};
pub(super) use status::status;
pub(super) use untested::untested;
