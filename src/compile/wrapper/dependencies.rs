//! Reads the dependency file that rustc writes for Cargo.

use std::path::Path;

use crate::project::relative;

/// The source files of a crate, relative to the folder that rustc ran in.
///
/// rustc writes one line `path:` for each file, after the rules that name
/// all of them. A space inside a path has a backslash before it.
pub(super) fn sources(dependency_file: &str, folder: &Path) -> Vec<String> {
  dependency_file
    .lines()
    .filter(|line| !line.starts_with('#'))
    .filter_map(|line| line.strip_suffix(':'))
    .map(|path| path.replace("\\ ", " "))
    .map(|path| relative(folder, Path::new(&path)))
    .collect()
}

#[cfg(test)]
#[path = "tests/dependencies.rs"]
mod tests;
