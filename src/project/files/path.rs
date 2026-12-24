//! Paths in one form for every platform.

use std::path::{Component, Path, PathBuf};

/// The path from a folder, with `/` between its parts on every platform. A
/// path such as `src/../data` becomes `data`.
pub(crate) fn relative(folder: &Path, path: &Path) -> String {
  let mut inside = PathBuf::new();

  for part in path.strip_prefix(folder).unwrap_or(path).components() {
    match part {
      Component::CurDir => {}
      Component::ParentDir if inside.file_name().is_some() => {
        inside.pop();
      }
      part => inside.push(part),
    }
  }

  inside.to_string_lossy().replace('\\', "/")
}
