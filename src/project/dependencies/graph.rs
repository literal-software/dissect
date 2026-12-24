//! Which package uses which.

use std::collections::{BTreeMap, HashMap, HashSet};

use cargo_metadata::{PackageId, Resolve};

use crate::fingerprint::{Digest, Hasher};

/// The packages with their own digests and what each of them uses.
pub(super) struct Graph<'a> {
  own: BTreeMap<&'a PackageId, Digest>,
  uses: HashMap<&'a PackageId, &'a [PackageId]>,
}

impl<'a> Graph<'a> {
  /// Joins the digests of the packages with the features that Cargo chose.
  /// A member of the workspace has no digest: its code is compared itself.
  pub fn new(
    resolve: &'a Resolve,
    mut own: BTreeMap<&'a PackageId, Digest>,
  ) -> Self {
    let mut uses = HashMap::new();

    for node in &resolve.nodes {
      uses.insert(&node.id, node.dependencies.as_slice());

      if let Some(digest) = own.get_mut(&node.id) {
        let mut hasher = Hasher::default();
        hasher.field(*digest);
        node
          .features
          .iter()
          .for_each(|it| hasher.field(it.as_str()));
        *digest = hasher.finish();
      }
    }

    Self { own, uses }
  }

  /// One digest for a package and everything that it uses.
  pub fn reach(&self, package: &PackageId) -> Digest {
    let mut seen = HashSet::from([package]);
    let mut todo = vec![package];
    let mut digests = Vec::new();

    while let Some(package) = todo.pop() {
      digests.extend(self.own.get(package));

      for next in self.uses.get(package).copied().unwrap_or_default() {
        if seen.insert(next) {
          todo.push(next);
        }
      }
    }

    Digest::of_set(digests)
  }
}
