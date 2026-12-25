//! The definitions of all crates as one graph.

use std::collections::{BTreeMap, HashSet};

use rayon::prelude::*;

use super::components::components;
use super::joined::{Joined, Node};
use super::outside::Outside;
use super::visits::Visits;
use crate::fingerprint::{Digest, Names, Role, Summary, symbol};
use crate::project::Dependencies;

/// The definitions of all crates, as a graph.
pub(super) struct Items {
  pub nodes: Vec<Node>,
  /// The names that each crate defines, then the names of the items for the
  /// code outside the workspace.
  names: Vec<Names>,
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
    let mut joined = Joined::new(&summaries);

    // A name that no summary defines belongs to a dependency or to the
    // standard library.
    let workspace_items = joined.nodes.len();
    let (outside, labels) =
      Outside::add(&mut joined.nodes, summaries.len(), dependencies);
    let edges = joined.edges(&summaries, &outside);

    let nodes = joined.nodes;
    let defined = summaries.into_iter().map(Summary::into_defined);
    let mut items = Self {
      nodes,
      names: defined.chain([labels]).collect(),
      edges,
      own_silent: Vec::new(),
    };

    items.own_silent = items.own_silent(workspace_items);
    items
  }

  /// The mangled name of an item, or the label of an item from outside.
  pub fn symbol(&self, node: usize) -> &str {
    self.nodes[node].name_in(&self.names)
  }

  /// Names the uncounted items whose path starts with a workspace crate, and
  /// the items after `workspace_items`, which are the dependencies. Only
  /// workspace crates have counted functions. A copy of generic code from a
  /// dependency starts with the name of that dependency.
  fn own_silent(&self, workspace_items: usize) -> Vec<Option<String>> {
    let counted = self
      .nodes
      .iter()
      .enumerate()
      .filter(|(_, node)| node.role == Role::Counted);
    let workspace: HashSet<_> = counted
      .filter_map(|(at, _)| symbol::home_crate(self.symbol(at)))
      .collect();

    self
      .nodes
      .par_iter()
      .enumerate()
      .map(|(at, node)| {
        let symbol = self.symbol(at);
        let home = symbol::home_crate(symbol);
        let own = home.is_some_and(|home| workspace.contains(home));
        let known = at >= workspace_items || own && node.role != Role::Counted;
        known.then(|| symbol::readable(symbol))
      })
      .collect()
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
