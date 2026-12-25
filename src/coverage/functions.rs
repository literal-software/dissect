//! One entry for each function of the source.

use std::collections::{BTreeMap, HashMap};

use super::path::{
  around_closure, name_in_source, of_trait, without_arguments,
  without_function_arguments,
};
use super::ran::{Coverage, Ran};
use crate::fingerprint::{Function, SourceLine};

/// A function as a person counts it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Covered {
  /// The path. It leaves out the parts in which the instances differ.
  pub path: String,
  /// Where the source of the function starts.
  pub source: Option<SourceLine>,
  /// Whether a comment excludes the function from the selection.
  pub ignored: bool,
  /// What the recorded tests did with it.
  pub(super) coverage: Coverage,
}

/// The place and the name that the instances of one function share.
type Key<'a> = (Option<(&'a str, u32)>, String);

/// Joins the instances of each function: those of a generic function, and
/// those of a default method for each type. A closure is a part of the
/// function around it when no test ran that function.
pub(super) fn functions<'a>(
  instances: impl Iterator<Item = &'a Function>,
  ran: &Ran<'_>,
) -> Vec<Covered> {
  let mut groups: BTreeMap<Key<'a>, Vec<&'a Function>> = BTreeMap::new();
  let mut functions = Vec::new();
  let mut coverage_of: HashMap<&str, Coverage> = HashMap::new();

  for instance in instances {
    groups.entry(key(instance)).or_default().push(instance);
  }

  for instances in groups.values() {
    let function = join(instances, ran);
    let paths = instances.iter().map(|it| it.readable.as_str());
    coverage_of.extend(paths.map(|path| (path, function.coverage)));
    functions.push(function);
  }

  let is_inside = |instance: &&Function| {
    functions_around(&instance.readable)
      .any(|path| coverage_of.get(path) == Some(&Coverage::Never))
  };
  let mut inside = groups.values().map(|it| it.iter().any(is_inside));

  // A closure that ran shows that its function ran too.
  functions.retain(|function| {
    let is_inside = inside.next().unwrap_or_default();
    !is_inside || function.coverage != Coverage::Never
  });
  functions.sort_by(|a, b| place(a).cmp(&place(b)));
  functions
}

fn place(function: &Covered) -> (Option<(&str, u32)>, &str) {
  let source = function.source.as_ref();
  (source.map(|it| (it.file.as_str(), it.line)), &function.path)
}

/// The functions and the closures around a closure, from the inside out.
fn functions_around(path: &str) -> impl Iterator<Item = &str> {
  std::iter::successors(around_closure(path), |it| around_closure(it))
}

/// Without a line, only the arguments of the function are certain not to name
/// another function.
fn key(function: &Function) -> Key<'_> {
  let path = without_function_arguments(&function.readable);

  match &function.source {
    Some(source) => (
      Some((&source.file, source.line)),
      name_in_source(&path).to_owned(),
    ),
    None => (None, path),
  }
}

fn join(instances: &[&Function], ran: &Ran<'_>) -> Covered {
  let coverage = instances.iter().map(|it| ran.coverage(it)).max();

  Covered {
    path: shared_path(instances),
    source: instances[0].source.clone(),
    ignored: instances[0].ignored,
    coverage: coverage.unwrap_or(Coverage::Never),
  }
}

/// The most exact path that is the same for all instances. The instances that
/// a macro makes can have no such path. They get the first one.
fn shared_path(instances: &[&Function]) -> String {
  let shared = |form: fn(&str) -> String| {
    let mut paths = instances.iter().map(|it| form(&it.readable));
    let first = paths.next()?;
    paths.all(|path| path == first).then_some(first)
  };

  shared(without_function_arguments)
    .or_else(|| shared(without_arguments))
    .or_else(|| shared(of_trait))
    .or_else(|| {
      let paths = instances.iter().map(|it| &it.readable);
      paths.min().map(|it| without_function_arguments(it))
    })
    .unwrap_or_default()
}
