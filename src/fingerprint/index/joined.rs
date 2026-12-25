//! Joins the items of the crates and finds what each item refers to.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use rayon::prelude::*;

use super::outside::Outside;
use crate::fingerprint::summary::Item;
use crate::fingerprint::{Digest, Names, Role, SourceLine, Summary};

/// One item of the graph: a function or a static of the workspace, or the
/// code of one crate from outside.
pub(super) struct Node {
  /// Which list of names has its name, and the number of the name there.
  name: (usize, u32),
  /// The hash of the code, with the content of each constant that it uses.
  pub digest: Digest,
  /// How a change of the item reaches a test.
  pub role: Role,
  /// Where the source of the function starts.
  pub source: Option<SourceLine>,
}

impl Node {
  /// An item with the name of this number in the list of this number.
  pub fn new(list: usize, name: u32, digest: Digest) -> Self {
    Self {
      name: (list, name),
      digest,
      role: Role::Silent,
      source: None,
    }
  }

  /// Finds its name in the lists of all names.
  pub fn name_in<'a>(&self, names: &'a [Names]) -> &'a str {
    names[self.name.0].get(self.name.1)
  }

  /// Joins a second copy of the item. Returns whether its code differs, so
  /// that its references count too.
  fn join(&mut self, other: &Item) -> bool {
    let differs = self.digest != other.digest;

    if differs {
      self.digest = Digest::of_set([self.digest, other.digest]);
    }

    if other.role == Role::Counted {
      self.role = Role::Counted;
      self.source.clone_from(&other.source);
    }

    differs
  }
}

/// The node of one item of a summary.
#[derive(Clone, Copy)]
struct Place {
  node: usize,
  /// Whether the references of this copy count. Those of a copy with the
  /// same code as an earlier one do not.
  adds_references: bool,
}

/// The items of all crates. Several crates can hold a copy of one item.
pub(super) struct Joined<'a> {
  pub nodes: Vec<Node>,
  positions: HashMap<&'a str, usize>,
  /// The place of each item, for each summary.
  places: Vec<Vec<Place>>,
}

impl<'a> Joined<'a> {
  /// Gives each name one node.
  pub fn new(summaries: &'a [Summary]) -> Self {
    let total = summaries.iter().map(|it| it.items().len()).sum();
    let mut joined = Self {
      nodes: Vec::with_capacity(total),
      positions: HashMap::with_capacity(total),
      places: Vec::with_capacity(summaries.len()),
    };

    for (list, summary) in summaries.iter().enumerate() {
      let items = summary.items().iter();
      let places = items.map(|item| joined.place(list, summary, item));
      let places = places.collect();
      joined.places.push(places);
    }

    joined
  }

  fn place(&mut self, list: usize, summary: &'a Summary, item: &Item) -> Place {
    match self.positions.entry(summary.name(item.name)) {
      Entry::Occupied(known) => Place {
        node: *known.get(),
        adds_references: self.nodes[*known.get()].join(item),
      },
      Entry::Vacant(free) => {
        let node = *free.insert(self.nodes.len());
        let mut new = Node::new(list, item.name, item.digest);
        new.role = item.role;
        new.source.clone_from(&item.source);
        self.nodes.push(new);

        Place {
          node,
          adds_references: true,
        }
      }
    }
  }

  /// The uncounted items that each item refers to.
  pub fn edges(
    &self,
    summaries: &[Summary],
    outside: &Outside,
  ) -> Vec<Vec<usize>> {
    let found: Vec<_> = summaries
      .par_iter()
      .zip(&self.places)
      .map(|(summary, places)| self.targets(summary, places, outside))
      .collect();
    let mut edges = vec![Vec::new(); self.nodes.len()];

    for (node, targets) in found.into_iter().flatten() {
      if edges[node].is_empty() {
        edges[node] = targets;
      } else {
        edges[node].extend(targets);
      }
    }

    edges.par_iter_mut().for_each(|targets| {
      targets.sort_unstable();
      targets.dedup();
    });
    edges
  }

  /// The targets of each item of one summary whose references count, with
  /// the node of the item.
  fn targets(
    &self,
    summary: &Summary,
    places: &[Place],
    outside: &Outside,
  ) -> Vec<(usize, Vec<usize>)> {
    let mut resolver = Resolver::new(self, summary, places, outside);
    let adding = places.iter().enumerate();
    let adding = adding.filter(|(_, place)| place.adds_references);

    adding
      .map(|(item, place)| {
        let mut targets = Vec::new();

        for number in summary.references(item) {
          targets.extend_from_slice(resolver.targets(*number));
        }

        (place.node, targets)
      })
      .collect()
  }

  /// The uncounted items that can hold the code of a name.
  fn find(&self, name: &str, outside: &Outside) -> Vec<usize> {
    match self.positions.get(name) {
      Some(node) => self.uncounted(*node).into_iter().collect(),
      None => outside.find(name),
    }
  }

  fn uncounted(&self, node: usize) -> Option<usize> {
    (self.nodes[node].role != Role::Counted).then_some(node)
  }
}

/// Finds the targets of the names of one summary. It looks for each name
/// once, and for a name that the crate defines it needs no search.
struct Resolver<'a> {
  joined: &'a Joined<'a>,
  summary: &'a Summary,
  outside: &'a Outside,
  /// The targets of each name, by its number.
  known: Vec<Option<Vec<usize>>>,
}

impl<'a> Resolver<'a> {
  fn new(
    joined: &'a Joined<'a>,
    summary: &'a Summary,
    places: &[Place],
    outside: &'a Outside,
  ) -> Self {
    let mut known = vec![None; summary.names() as usize];

    for (item, place) in summary.items().iter().zip(places) {
      let target = joined.uncounted(place.node);
      known[item.name as usize] = Some(target.into_iter().collect());
    }

    Self {
      joined,
      summary,
      outside,
      known,
    }
  }

  fn targets(&mut self, number: u32) -> &[usize] {
    let (joined, summary) = (self.joined, self.summary);

    self.known[number as usize]
      .get_or_insert_with(|| joined.find(summary.name(number), self.outside))
  }
}
