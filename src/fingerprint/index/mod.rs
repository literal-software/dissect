//! All functions of a build, each with one digest.
//!
//! A recording lists only the functions that the coverage counts. It does not
//! show derived impls, statics or generic code of dependencies. The digest of
//! each counted function also covers the code of this kind that it refers to.

mod components;
mod items;
mod joined;
mod outside;
mod visits;

use std::collections::{BTreeMap, HashMap};

use md5::{Digest as _, Md5};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Digest, Role, SourceLine, Summary, Uncalled, symbol};
use crate::project::Dependencies;
use items::Items;

/// The position of a function in an [`Index`].
pub(crate) type FunctionId = u32;

/// The functions of one build.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Index {
  functions: Vec<Function>,
  /// The functions without code. No test can run them, so only the machine
  /// that built the tests has them.
  #[serde(skip)]
  uncalled: Vec<Function>,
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
pub(crate) struct Function {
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
  /// Whether a comment excludes the function from the selection.
  pub ignored: bool,
}

impl Index {
  /// Joins the crates of a build with the crates that they depend on.
  pub fn new(mut summaries: Vec<Summary>, dependencies: &Dependencies) -> Self {
    let uncalled = take_uncalled(&mut summaries);
    let items = Items::collect(summaries, dependencies);
    let reach = items.reach();
    let mut index = Self {
      startup: items.startup(&reach),
      silent: items.silent_of_workspace(),
      uncalled,
      ..Self::default()
    };

    for (function, reference) in counted_functions(&items, &reach) {
      let id = index.insert_function(function);
      index.by_reference.insert(reference, id);
    }

    index
  }

  /// Excludes the functions whose first line passes the test.
  pub fn ignore(&mut self, is_ignored: impl Fn(&SourceLine) -> bool) {
    let functions = self.functions.iter_mut();

    for function in functions.chain(&mut self.uncalled) {
      function.ignored = function.source.as_ref().is_some_and(&is_ignored);
    }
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

  /// Every function, in the order of its position.
  pub fn functions(&self) -> &[Function] {
    &self.functions
  }

  /// The functions that have no code in at least one crate of the build,
  /// because nothing calls them there. Another crate can have their code.
  pub fn uncalled(&self) -> &[Function] {
    &self.uncalled
  }

  /// The hash of the code that can run before `main`.
  pub fn startup(&self) -> Digest {
    self.startup
  }

  /// The uncounted items of the workspace.
  pub fn silent(&self) -> &BTreeMap<String, Digest> {
    &self.silent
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

/// The counted functions in the order of their items, each with the hash by
/// which a profile names it.
fn counted_functions(items: &Items, reach: &[Digest]) -> Vec<(Function, u64)> {
  let nodes = 0..items.nodes.len();
  let is_counted = |node: &usize| items.nodes[*node].role == Role::Counted;
  let counted: Vec<_> = nodes.filter(is_counted).collect();

  counted
    .par_iter()
    .map_init(
      || items.visits(),
      |visits, &node| {
        let item = &items.nodes[node];
        let symbol = items.symbol(node);
        let function = Function {
          name: symbol::normalize(symbol).into_owned(),
          readable: symbol::readable(symbol),
          own: item.digest,
          digest: reach[node],
          source: item.source.clone(),
          silent: items.silent_reached_from(node, visits),
          ignored: false,
        };

        (function, reference_of(symbol))
      },
    )
    .collect()
}

/// Removes the functions without code from the summaries. They change the
/// digest of no other item.
fn take_uncalled(summaries: &mut [Summary]) -> Vec<Function> {
  let taken = summaries
    .iter_mut()
    .flat_map(|summary| std::mem::take(&mut summary.uncalled));

  taken.map(without_code).collect()
}

fn without_code(function: Uncalled) -> Function {
  let digest = Digest::of("");

  Function {
    name: symbol::normalize(&function.symbol).into_owned(),
    readable: symbol::readable(&function.symbol),
    own: digest,
    digest,
    source: function.source,
    silent: Vec::new(),
    ignored: false,
  }
}

/// The hash by which the profile runtime names a function.
pub(crate) fn reference_of(symbol: &str) -> u64 {
  let hash = Md5::digest(symbol.as_bytes());
  let mut first = [0; 8];
  first.copy_from_slice(&hash[..8]);
  u64::from_le_bytes(first)
}

#[cfg(test)]
#[path = "tests/index.rs"]
mod tests;
