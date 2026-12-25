//! Names a call of rustc, so that Cargo's messages and the summaries agree.
//!
//! The target folder also holds the crates of other shards. The names tell
//! which of the summaries belong to the present build.

/// The name of a test program. `identity` is the one that Cargo gives it.
pub(super) fn test(identity: &str) -> String {
  format!("test {}", identity.trim_start_matches('-'))
}

/// Whether the name is that of a test program.
pub(super) fn is_test(unit: &str) -> bool {
  unit.starts_with("test ")
}

/// The name of a library or a normal program. The path of a program has no
/// identity.
pub(super) fn crate_of(package: &str, name: &str, is_program: bool) -> String {
  let kind = if is_program { "program" } else { "library" };
  format!("{kind} {} of {package}", name.replace('-', "_"))
}
