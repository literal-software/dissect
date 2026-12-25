//! Finds out whether the workspace has code that a comment excludes.

use ignore::DirEntry;
use rayon::prelude::*;

use super::walk::walk;
use crate::project::Workspace;

/// The comment that excludes the next item from the selection.
pub(crate) const MARK: &str = "// dissect: ignore";

/// Whether a source file of the workspace contains the comment. It can also
/// be in a file that the build does not use, or in a text.
pub(in crate::project) fn has_mark(workspace: &Workspace) -> bool {
  walk(workspace)
    .filter_map(Result::ok)
    .map(DirEntry::into_path)
    .filter(|path| path.extension().is_some_and(|it| it == "rs"))
    .par_bridge()
    .filter_map(|path| std::fs::read_to_string(path).ok())
    .any(|text| text.contains(MARK))
}

#[cfg(test)]
#[path = "tests/marks.rs"]
mod tests;
