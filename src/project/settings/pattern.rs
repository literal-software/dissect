//! Glob patterns for paths and for test names.

use anyhow::{Context, Result};
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use serde::{Deserialize, Serialize};

/// A list of glob patterns.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "Vec<String>", into = "Vec<String>")]
pub(crate) struct Patterns {
  texts: Vec<String>,
  paths: GlobSet,
  names: GlobSet,
}

impl Patterns {
  /// Compiles the patterns.
  ///
  /// # Errors
  ///
  /// Returns an error for a pattern with a syntax error.
  pub fn new(texts: Vec<String>) -> Result<Self> {
    let paths = compile(&texts, true)?;
    let names = compile(&texts, false)?;
    Ok(Self {
      texts,
      paths,
      names,
    })
  }

  /// Whether a pattern matches the path. `*` stays inside one folder.
  pub fn match_path(&self, path: &str) -> bool {
    self.paths.is_match(path)
  }

  /// Whether a pattern matches the test name. `*` matches any text.
  pub fn match_name(&self, name: &str) -> bool {
    self.names.is_match(name)
  }
}

fn compile(texts: &[String], stay_in_folder: bool) -> Result<GlobSet> {
  let mut builder = GlobSetBuilder::new();

  for text in texts {
    let glob = GlobBuilder::new(text)
      .literal_separator(stay_in_folder)
      .build()
      .with_context(|| format!("`{text}` is not a valid pattern"))?;
    builder.add(glob);
  }

  Ok(builder.build()?)
}

impl Default for Patterns {
  fn default() -> Self {
    Self {
      texts: Vec::new(),
      paths: GlobSet::empty(),
      names: GlobSet::empty(),
    }
  }
}

impl TryFrom<Vec<String>> for Patterns {
  type Error = anyhow::Error;

  fn try_from(texts: Vec<String>) -> Result<Self> {
    Self::new(texts)
  }
}

impl From<Patterns> for Vec<String> {
  fn from(patterns: Patterns) -> Self {
    patterns.texts
  }
}
