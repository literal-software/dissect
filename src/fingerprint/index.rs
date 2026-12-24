//! All functions of a build, each with one digest.
//!
//! A recording lists only the functions that the coverage counts. It does not
//! show derived impls, statics or generic code of dependencies. The digest of
//! each counted function also covers the code of this kind that it refers to.

use std::collections::{BTreeMap, HashMap, HashSet};

use md5::{Digest as _, Md5};
use serde::{Deserialize, Serialize};

use super::graph::components;
use super::{Definition, Digest, Role, SourceLine, Summary, symbol};

/// The position of a function in an [`Index`].
pub type FunctionId = u32;

/// The functions of one build.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Index {
  functions: Vec<Function>,
  /// The profile runtime names a function by a hash of its mangled name.
  by_reference: HashMap<u64, FunctionId>,
  by_name: HashMap<String, FunctionId>,
  /// The uncounted items of the workspace by their readable path, to
  /// explain a change.
  silent: BTreeMap<String, Digest>,
  startup: Digest,
}

/// A function that the coverage counts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Function {
  /// The mangled name without its disambiguators.
  pub name: String,
  /// The path as a person writes it.
  pub readable: String,
  /// The hash of the function's own code.
  pub own: Digest,
  /// The hash of its code and of the uncounted code that it reaches.
  pub digest: Digest,
  /// Where the source of the function starts.
  pub source: Option<SourceLine>,
  /// The uncounted items of the workspace that the function reaches.
  pub silent: Vec<String>,
}

impl Index {
  /// Joins the crates of a build.
  pub fn new(summaries: Vec<Summary>) -> Self {
    let items = Items::collect(summaries);
    let reach = items.reach();
    let mut index = Self {
      startup: items.startup(&reach),
      silent: items.silent_of_workspace(),
      ..Self::default()
    };

    for node in 0..items.nodes.len() {
      if items.nodes[node].role == Role::Counted {
        index.insert(&items, &reach, node);
      }
    }

    index
  }

  /// The function with this name.
  pub fn by_name(&self, name: &str) -> Option<&Function> {
    self.by_name.get(name).map(|id| self.function(*id))
  }

  /// The function that a raw profile names by its hash.
  pub fn by_reference(&self, reference: u64) -> Option<FunctionId> {
    self.by_reference.get(&reference).copied()
  }

  /// The function at this position.
  pub fn function(&self, id: FunctionId) -> &Function {
    &self.functions[id as usize]
  }

  /// The hash of the code that can run before `main`.
  pub fn startup(&self) -> Digest {
    self.startup
  }

  /// The uncounted items of the workspace.
  pub fn silent(&self) -> &BTreeMap<String, Digest> {
    &self.silent
  }

  /// The number of functions.
  pub fn len(&self) -> usize {
    self.functions.len()
  }

  /// Whether the build has no functions.
  pub fn is_empty(&self) -> bool {
    self.functions.is_empty()
  }

  fn insert(&mut self, items: &Items, reach: &[Digest], node: usize) {
    let item = &items.nodes[node];
    let function = Function {
      name: symbol::normalize(&item.symbol).into_owned(),
      readable: symbol::readable(&item.symbol),
      own: item.digest,
      digest: reach[node],
      source: item.source.clone(),
      silent: items.silent_reached_from(node),
    };

    let id = self.insert_function(function);
    self.by_reference.insert(reference_of(&item.symbol), id);
  }

  /// Two crates can define the same name, such as a library and its test
  /// build. They share one entry, which changes when either of them does.
  fn insert_function(&mut self, function: Function) -> FunctionId {
    if let Some(&id) = self.by_name.get(&function.name) {
      let known = &mut self.functions[id as usize];
      known.own = Digest::of_set([known.own, function.own]);
      known.digest = Digest::of_set([known.digest, function.digest]);
      known.silent.extend(function.silent);
      known.silent.sort_unstable();
      known.silent.dedup();
      return id;
    }

    let id = FunctionId::try_from(self.functions.len())
      .expect("a build has fewer than four billion functions");
    self.by_name.insert(function.name.clone(), id);
    self.functions.push(function);
    id
  }
}

/// The hash by which the profile runtime names a function.
pub fn reference_of(symbol: &str) -> u64 {
  let hash = Md5::digest(symbol.as_bytes());
  let mut first = [0; 8];
  first.copy_from_slice(&hash[..8]);
  u64::from_le_bytes(first)
}

/// The definitions of all crates, as a graph.
struct Items {
  nodes: Vec<Definition>,
  /// References to uncounted items only. A counted function appears in the
  /// recording itself, so its callers do not take over its digest.
  edges: Vec<Vec<usize>>,
  /// The uncounted items that the workspace itself defines.
  own_silent: Vec<bool>,
}

impl Items {
  fn collect(summaries: Vec<Summary>) -> Self {
    let mut nodes: Vec<Definition> = Vec::new();
    let mut positions: HashMap<String, usize> = HashMap::new();
    let definitions = summaries.into_iter().flat_map(|it| it.definitions);

    // Several crates can hold a copy of one item.
    for definition in definitions {
      if let Some(&at) = positions.get(&definition.symbol) {
        join(&mut nodes[at], definition);
      } else {
        positions.insert(definition.symbol.clone(), nodes.len());
        nodes.push(definition);
      }
    }

    // Leave out names that no summary defines.
    let edges = nodes
      .iter()
      .map(|node| {
        let known = node.references.iter().filter_map(|it| positions.get(it));
        known
          .copied()
          .filter(|at| nodes[*at].role != Role::Counted)
          .collect()
      })
      .collect();

    let own_silent = own_silent(&nodes);
    Self {
      nodes,
      edges,
      own_silent,
    }
  }

  /// The digest of each item together with the uncounted items it reaches.
  fn reach(&self) -> Vec<Digest> {
    let mut reach: Vec<_> = self.nodes.iter().map(|it| it.digest).collect();

    for component in components(&self.edges) {
      let inside = component.iter().map(|node| self.nodes[*node].digest);
      let below = component
        .iter()
        .flat_map(|node| &self.edges[*node])
        .filter(|target| !component.contains(target))
        .map(|target| reach[*target]);
      let digest = Digest::of_set(inside.chain(below));

      for node in component {
        reach[node] = digest;
      }
    }

    reach
  }

  fn startup(&self, reach: &[Digest]) -> Digest {
    let runs_first =
      |(node, _): &(usize, _)| self.nodes[*node].role == Role::Startup;

    Digest::of_set(
      reach
        .iter()
        .enumerate()
        .filter(runs_first)
        .map(|(_, digest)| *digest),
    )
  }

  fn silent_of_workspace(&self) -> BTreeMap<String, Digest> {
    let mut found = BTreeMap::new();

    for node in 0..self.nodes.len() {
      if self.own_silent[node] {
        let item = &self.nodes[node];
        let name = symbol::readable(&item.symbol);
        found
          .entry(name)
          .and_modify(|known| *known = Digest::of_set([*known, item.digest]))
          .or_insert(item.digest);
      }
    }

    found
  }

  fn silent_reached_from(&self, start: usize) -> Vec<String> {
    let mut seen = HashSet::from([start]);
    let mut todo = vec![start];
    let mut found = Vec::new();

    while let Some(node) = todo.pop() {
      for &target in &self.edges[node] {
        if seen.insert(target) {
          todo.push(target);
        }
      }

      if node != start && self.own_silent[node] {
        found.push(symbol::readable(&self.nodes[node].symbol));
      }
    }

    found.sort_unstable();
    found.dedup();
    found
  }
}

/// Marks the uncounted items whose path starts with a workspace crate. Only
/// workspace crates have counted functions. A copy of generic code from a
/// dependency starts with the name of that dependency.
fn own_silent(nodes: &[Definition]) -> Vec<bool> {
  let workspace: HashSet<_> = nodes
    .iter()
    .filter(|node| node.role == Role::Counted)
    .filter_map(|node| symbol::home_crate(&node.symbol))
    .collect();

  nodes
    .iter()
    .map(|node| {
      let home = symbol::home_crate(&node.symbol);
      let own = home.is_some_and(|home| workspace.contains(home));
      own && node.role != Role::Counted
    })
    .collect()
}

/// Joins two copies of one item. Identical copies keep their digest.
fn join(known: &mut Definition, other: Definition) {
  if known.digest != other.digest {
    known.digest = Digest::of_set([known.digest, other.digest]);
    known.references.extend(other.references);
  }

  if other.role == Role::Counted {
    known.role = Role::Counted;
    known.source = other.source;
  }
}

#[cfg(test)]
#[path = "index_tests.rs"]
mod tests;
