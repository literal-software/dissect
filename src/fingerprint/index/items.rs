//! The definitions of all crates as one graph.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::components::components;
use super::outside::Outside;
use crate::fingerprint::{Definition, Digest, Role, Summary, symbol};
use crate::project::Dependencies;

/// The definitions of all crates, as a graph.
pub(super) struct Items {
  pub nodes: Vec<Definition>,
  /// References to uncounted items only. A counted function appears in the
  /// recording itself, so its callers do not take over its digest.
  edges: Vec<Vec<usize>>,
  /// The uncounted items that a person knows: those that the workspace
  /// defines, and the dependencies.
  own_silent: Vec<bool>,
}

impl Items {
  /// Joins the definitions of the crates.
  pub fn collect(summaries: Vec<Summary>, dependencies: &Dependencies) -> Self {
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

    // A name that no summary defines belongs to a dependency or to the
    // standard library.
    let workspace_items = nodes.len();
    let mut outside = Outside::add(&mut nodes, dependencies);
    let edges = nodes
      .iter()
      .map(|node| {
        let mut targets = Vec::new();

        for name in &node.references {
          match positions.get(name) {
            Some(at) if nodes[*at].role == Role::Counted => {}
            Some(at) => targets.push(*at),
            None => targets.extend(outside.find(name)),
          }
        }

        targets.sort_unstable();
        targets.dedup();
        targets
      })
      .collect();

    let mut own_silent = own_silent(&nodes);
    own_silent[workspace_items..].fill(true);
    Self {
      nodes,
      edges,
      own_silent,
    }
  }

  /// The digest of each item together with the uncounted items it reaches.
  pub fn reach(&self) -> Vec<Digest> {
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

  /// One digest for all code that can run before `main`.
  pub fn startup(&self, reach: &[Digest]) -> Digest {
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

  /// The digests of the uncounted workspace items, by readable path.
  pub fn silent_of_workspace(&self) -> BTreeMap<String, Digest> {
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

  /// The uncounted workspace items that a node reaches.
  pub fn silent_reached_from(&self, start: usize) -> Vec<String> {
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
