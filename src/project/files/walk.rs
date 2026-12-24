//! Finds the files that belong to the project.

use std::fs;
use std::path::Path;

use anyhow::Result;
use ignore::{DirEntry, Walk, WalkBuilder};

use crate::project::Workspace;

/// The file that marks a folder of generated files, as Cargo does for its
/// target folder. See <https://bford.info/cachedir/>.
const CACHE_TAG: &str = "CACHEDIR.TAG";

const CACHE_SIGNATURE: &str = "Signature: 8a477f597d28d172789f06886806bc55\n";

/// Every entry that git does not ignore, outside the target folders.
pub(super) fn walk(workspace: &Workspace) -> Walk {
  let target = workspace.target_folder().to_owned();

  WalkBuilder::new(&workspace.root)
    .hidden(false)
    .require_git(false)
    .filter_entry(move |entry| entry.path() != target && !is_generated(entry))
    .build()
}

/// Whether the entry is the git folder or a folder of generated files.
pub(in crate::project) fn is_generated(entry: &DirEntry) -> bool {
  entry.file_name() == ".git" || entry.path().join(CACHE_TAG).exists()
}

/// Marks a folder whose files do not belong to the project.
///
/// # Errors
///
/// Returns an error when the folder cannot be written.
pub(crate) fn mark_generated(folder: &Path) -> Result<()> {
  fs::create_dir_all(folder)?;
  fs::write(folder.join(CACHE_TAG), CACHE_SIGNATURE)?;
  Ok(())
}
