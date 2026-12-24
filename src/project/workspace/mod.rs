//! The location and the packages of the workspace.

mod options;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use cargo_metadata::{Metadata, MetadataCommand, Package};

pub(crate) use options::BuildOptions;

use super::Settings;

/// A Cargo workspace and the folder that holds the data of this tool.
pub(crate) struct Workspace {
  /// The folder of the workspace manifest.
  pub root: PathBuf,
  /// The settings of the project.
  pub settings: Settings,
  metadata: Metadata,
  folder: PathBuf,
}

impl Workspace {
  /// Finds the workspace of the current folder.
  ///
  /// # Errors
  ///
  /// Returns an error when Cargo finds no manifest or the settings are not
  /// valid.
  pub fn find(options: &BuildOptions) -> Result<Self> {
    let mut command = MetadataCommand::new();

    if options.locked {
      command.other_options(vec!["--locked".to_owned()]);
    }

    Self::read(&command, options)
  }

  /// Finds the workspace without its dependencies. A machine that only runs
  /// or merges tests needs no access to them.
  ///
  /// # Errors
  ///
  /// Returns an error when Cargo finds no manifest or the settings are not
  /// valid.
  pub fn find_alone(options: &BuildOptions) -> Result<Self> {
    Self::read(MetadataCommand::new().no_deps(), options)
  }

  fn read(command: &MetadataCommand, options: &BuildOptions) -> Result<Self> {
    let metadata = command.exec().context("Cargo cannot read this project")?;
    let folder = metadata.target_directory.join("dissect");

    Ok(Self {
      root: metadata.workspace_root.clone().into(),
      settings: Settings::read(&metadata)?,
      folder: folder.join(options.folder()).into(),
      metadata,
    })
  }

  /// The packages of the workspace.
  pub fn members(&self) -> Vec<&Package> {
    self.metadata.workspace_packages()
  }

  /// The folders of the packages outside the workspace that Cargo uses from
  /// a path.
  pub fn outside_packages(&self) -> Vec<&Path> {
    let members = &self.metadata.workspace_members;

    self
      .metadata
      .packages
      .iter()
      .filter(|it| it.source.is_none() && !members.contains(&it.id))
      .filter_map(|it| it.manifest_path.parent())
      .map(cargo_metadata::camino::Utf8Path::as_std_path)
      .collect()
  }

  /// Every manifest of the workspace, and the lockfile.
  pub fn manifests(&self) -> Vec<PathBuf> {
    let members = self.members();
    let mut paths: Vec<PathBuf> = members
      .iter()
      .map(|it| it.manifest_path.clone().into())
      .collect();

    paths.extend(["Cargo.toml", "Cargo.lock"].map(|it| self.root.join(it)));
    paths.sort();
    paths.dedup();
    paths
  }

  /// The target folder of the project's normal builds.
  pub fn target_folder(&self) -> &Path {
    self.metadata.target_directory.as_std_path()
  }

  /// The folder with all data for this set of build options.
  pub fn data_folder(&self) -> &Path {
    &self.folder
  }

  /// The target folder of the instrumented build. Its name is the one that
  /// a nextest archive uses.
  pub fn build_folder(&self) -> PathBuf {
    self.folder.join("target")
  }

  /// The folder with one summary for each compiled crate.
  pub fn summary_folder(&self) -> PathBuf {
    self.folder.join("summaries")
  }

  /// The file that says which environment the summaries belong to. It is one
  /// of them, so a cache cannot keep it without them.
  pub fn environment_file(&self) -> PathBuf {
    self.summary_folder().join("environment")
  }

  /// The file with the record of each test.
  pub fn record_file(&self) -> PathBuf {
    self.folder.join("record")
  }
}
