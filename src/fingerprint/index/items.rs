//! The definitions of all crates as one graph.

use std::collections::{BTreeMap, HashMap, HashSet};

use rayon::prelude::*;

use super::components::components;
use super::outside::Outside;
use super::visits::Visits;
use crate::fingerprint::{Definition, Digest, Role, Summary, symbol};
use crate::project::Dependencies;

/// The definitions of all crates, as a graph.
pub(super) struct Items {
  pub nodes: Vec<Definition>,
  /// References to uncounted items only. A counted function appears in the
  /// recording itself, so its callers do not take over its digest.
  edges: Vec<Vec<usize>>,
  /// The readable path of each uncounted item that a person knows: those
  /// that the workspace defines, and the dependencies.
  own_silent: Vec<Option<String>>,
}

impl Items {
  /// Joins the definitions of the crates.
  pub fn collect(summaries: Vec<Summary>, dependencies: &Dependencies) -> Self {
    let total = summaries.iter().map(|it| it.definitions.len()).sum();
    let mut nodes: Vec<Definition> = Vec::with_capacity(total);
    let mut positions: HashMap<String, usize> = HashMap::with_capacity(total);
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
    let outside = Outside::add(&mut nodes, dependencies);

    Self {
      edges: edges(&nodes, &positions, &outside),
      own_silent: own_silent(&nodes, workspace_items),
      nodes,
    }
  }

  /// The memory for the searches of one thread.
  pub fn visits(&self) -> Visits {
    Visits::new(self.nodes.len())
  }

  /// The digest of each item together with the uncounted items it reaches.
  pub fn reach(&self) -> Vec<Digest> {
    let mut reach: Vec<_> = self.nodes.iter().map(|it| it.digest).collect();
    let mut group = vec![usize::MAX; self.nodes.len()];
    let components = components(&self.edges);

    for (number, component) in components.into_iter().enumerate() {
      for node in &component {
        group[*node] = number;
      }

      let inside = component.iter().map(|node| self.nodes[*node].digest);
      let below = component
        .iter()
        .flat_map(|node| &self.edges[*node])
        .filter(|target| group[**target] != number)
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

    for (node, name) in self.own_silent.iter().enumerate() {
      if let Some(name) = name {
        let digest = self.nodes[node].digest;
        found
          .entry(name.clone())
          .and_modify(|known| *known = Digest::of_set([*known, digest]))
          .or_insert(digest);
      }
    }

    found
  }

  /// The uncounted workspace items that a node reaches.
  pub fn silent_reached_from(
    &self,
    start: usize,
    visits: &mut Visits,
  ) -> Vec<String> {
    let mut todo = vec![start];
    let mut found = Vec::new();
    visits.start();
    visits.mark(start);

    while let Some(node) = todo.pop() {
      for &target in &self.edges[node] {
        if visits.mark(target) {
          todo.push(target);
        }
      }

      if node != start {
        found.extend(self.own_silent[node].clone());
      }
    }

    found.sort_unstable();
    found.dedup();
    found
  }
}

/// The uncounted items that each item refers to. The items after the first
/// `positions.len()` stand for the code outside the workspace.
fn edges(
  nodes: &[Definition],
  positions: &HashMap<String, usize>,
  outside: &Outside,
) -> Vec<Vec<usize>> {
  nodes
    .par_iter()
    .map_init(HashMap::new, |known, node| {
      let mut targets = Vec::new();

      for name in &node.references {
        match positions.get(name) {
          Some(at) if nodes[*at].role == Role::Counted => {}
          Some(at) => targets.push(*at),
          None => {
            let name = name.as_str();
            let found = known.entry(name).or_insert_with(|| outside.find(name));
            targets.extend(found.iter().copied());
          }
        }
      }

      targets.sort_unstable();
      targets.dedup();
      targets
    })
    .collect()
}

/// Names the uncounted items whose path starts with a workspace crate, and
/// the items after `workspace_items`, which are the dependencies. Only
/// workspace crates have counted functions. A copy of generic code from a
/// dependency starts with the name of that dependency.
fn own_silent(
  nodes: &[Definition],
  workspace_items: usize,
) -> Vec<Option<String>> {
  let workspace: HashSet<_> = nodes
    .iter()
    .filter(|node| node.role == Role::Counted)
    .filter_map(|node| symbol::home_crate(&node.symbol))
    .collect();

  nodes
    .par_iter()
    .enumerate()
    .map(|(at, node)| {
      let home = symbol::home_crate(&node.symbol);
      let own = home.is_some_and(|home| workspace.contains(home));
      let known = at >= workspace_items || own && node.role != Role::Counted;
      known.then(|| symbol::readable(&node.symbol))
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
