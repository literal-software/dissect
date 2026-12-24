//! The crates from outside the workspace in the graph.

use std::collections::HashMap;

use crate::fingerprint::{Definition, Digest, Role, symbol};
use crate::project::Dependencies;

/// The item for the libraries in other languages.
const NATIVE: &str = "the native libraries";

/// How the names of functions start that the compiler itself calls.
const RUNTIME: [&str; 10] = [
  "memcpy", "memmove", "memset", "memcmp", "bcmp", "llvm.", "__rust", "rust_",
  "_Unwind_", "__llvm",
];

/// Finds the items that stand for the code outside the workspace.
#[derive(Default)]
pub(super) struct Outside {
  crates: HashMap<String, usize>,
  native: Option<usize>,
  known: HashMap<String, Vec<usize>>,
}

impl Outside {
  /// Adds one item for each crate. No test can show whether it ran the code
  /// of a dependency, so the items are uncounted.
  pub fn add(nodes: &mut Vec<Definition>, dependencies: &Dependencies) -> Self {
    let mut outside = Self::default();

    for (name, digest) in dependencies.crates() {
      let label = format!("the dependency {name}");
      outside.crates.insert(name.to_owned(), nodes.len());
      nodes.push(item(label, digest));
    }

    if let Some(digest) = dependencies.native() {
      outside.native = Some(nodes.len());
      nodes.push(item(NATIVE.to_owned(), digest));
    }

    outside
  }

  /// The items that can hold the code of a name that no workspace crate
  /// defines.
  pub fn find(&mut self, name: &str) -> &[usize] {
    if !self.known.contains_key(name) {
      let found = self.search(name);
      self.known.insert(name.to_owned(), found);
    }

    &self.known[name]
  }

  fn search(&self, name: &str) -> Vec<usize> {
    if symbol::is_mangled(name) {
      let roots = symbol::roots(name);
      let mut found: Vec<_> = roots
        .iter()
        .filter_map(|root| self.crates.get(root).copied())
        .collect();
      found.sort_unstable();
      found.dedup();
      return found;
    }

    let is_runtime = RUNTIME.iter().any(|start| name.starts_with(start));
    self.native.filter(|_| !is_runtime).into_iter().collect()
  }
}

fn item(symbol: String, digest: Digest) -> Definition {
  Definition {
    symbol,
    digest,
    references: Vec::new(),
    role: Role::Silent,
    source: None,
  }
}
