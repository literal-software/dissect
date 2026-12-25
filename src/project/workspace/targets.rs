//! The test programs of the workspace, as Cargo's options select them.

use std::collections::BTreeMap;

use anyhow::{Result, ensure};
use cargo_metadata::{Metadata, Package, Target, TargetKind};

use super::BuildOptions;
use super::effort::effort;
use crate::project::settings::Patterns;

/// Test programs that Cargo selects with the same option. The option has the
/// name of a target without its package, so two packages can share it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Group {
  /// The option, such as `--test api`.
  pub flags: Vec<String>,
  /// How much work the compiler has with the programs.
  pub effort: u64,
}

/// The test programs that these options build.
///
/// # Errors
///
/// Returns an error when the name of a package is not a valid pattern, or
/// when the packages do not have a program that the options name.
pub(super) fn groups(
  metadata: &Metadata,
  options: &BuildOptions,
) -> Result<Vec<Group>> {
  let mut groups: BTreeMap<Vec<String>, u64> = BTreeMap::new();
  let programs = options.programs();

  for package in packages(metadata, options)? {
    let targets = package.targets.iter().filter(|it| it.test);

    for target in targets.filter(|it| has_features(metadata, package, it)) {
      if let Some(flags) = flags(target) {
        *groups.entry(flags).or_default() += effort(target);
      }
    }
  }

  // Cargo compiles every program when it gets no name.
  for program in &programs {
    let is_known = groups.contains_key(program);
    ensure!(is_known, "no package has {}", program.join(" "));
  }

  let groups = groups.into_iter();
  let is_chosen =
    |it: &Vec<String>| programs.is_empty() || programs.contains(it);
  Ok(
    groups
      .filter(|(flags, _)| is_chosen(flags))
      .map(|(flags, effort)| Group { flags, effort })
      .collect(),
  )
}

/// The packages that Cargo tests with these options.
fn packages<'a>(
  metadata: &'a Metadata,
  options: &BuildOptions,
) -> Result<Vec<&'a Package>> {
  let named = Patterns::new(options.package.clone())?;
  let excluded = Patterns::new(options.exclude.clone())?;

  if !options.workspace && options.package.is_empty() {
    return Ok(metadata.workspace_default_packages());
  }

  let members = metadata.workspace_packages().into_iter();
  Ok(
    members
      .filter(|it| options.workspace || named.match_name(&it.name))
      .filter(|it| !excluded.match_name(&it.name))
      .collect(),
  )
}

/// Whether Cargo builds the target. It leaves out a target whose
/// `required-features` are off, but refuses it when an option names it.
fn has_features(metadata: &Metadata, package: &Package, it: &Target) -> bool {
  let nodes = metadata.resolve.iter().flat_map(|it| &it.nodes);
  let node = nodes.into_iter().find(|node| node.id == package.id);

  node.is_none_or(|node| {
    let mut required = it.required_features.iter();
    required
      .all(|name| node.features.iter().any(|it| it.as_str() == name.as_str()))
  })
}

/// The option that selects the target. A build script is no test program.
fn flags(target: &Target) -> Option<Vec<String>> {
  let flag = match target.kind.first()? {
    TargetKind::CustomBuild => return None,
    TargetKind::Test => "--test",
    TargetKind::Bin => "--bin",
    TargetKind::Example => "--example",
    TargetKind::Bench => "--bench",
    _ => return Some(vec!["--lib".to_owned()]),
  };

  Some(vec![flag.to_owned(), target.name.clone()])
}
