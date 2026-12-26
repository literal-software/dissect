//! The location and the packages of the workspace.

mod effort;
mod options;
mod shard;
mod targets;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::{Context, Result};
use cargo_metadata::{
  CargoOpt, Metadata, MetadataCommand, Package, Resolve, Target, TargetKind,
};

pub(crate) use options::BuildOptions;
pub(crate) use shard::Shard;

use crate::fingerprint::Digest;

use super::files::has_mark;
use super::{Settings, host, relative};
use targets::groups;

/// A Cargo workspace and the folder that holds the data of this tool.
pub(crate) struct Workspace {
  /// The folder of the workspace manifest.
  pub root: PathBuf,
  /// The settings of the project.
  pub settings: Settings,
  /// The options that make Cargo compile only the test programs of this
  /// machine. They are empty when one machine compiles all of them.
  pub targets: Vec<String>,
  shard: Option<Shard>,
  /// The test programs that the options name, if they do.
  programs: Option<Digest>,
  has_marks: OnceLock<bool>,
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
    let mut other = vec![format!("--filter-platform={}", host()?)];

    if options.locked {
      other.push("--locked".to_owned());
    }

    // A named feature can belong to one package only, and Cargo then refuses
    // it for the others. All features show at least the same dependencies.
    if options.all_features || !options.features.is_empty() {
      command.features(CargoOpt::AllFeatures);
    } else if options.no_default_features {
      command.features(CargoOpt::NoDefaultFeatures);
    }

    command.other_options(other);

    let mut workspace = Self::read(&command, options)?;

    if let Some(shard) = options.shard {
      workspace.take(shard, options)?;
    } else if !options.programs().is_empty() {
      let groups = groups(&workspace.metadata, options)?.into_iter();
      workspace.targets = groups.flat_map(|it| it.flags).collect();
    }

    Ok(workspace)
  }

  /// Leaves only the test programs of one shard.
  ///
  /// # Errors
  ///
  /// Returns an error when there are fewer groups of programs than shards.
  pub fn take(&mut self, shard: Shard, options: &BuildOptions) -> Result<()> {
    let groups = shard.pick(groups(&self.metadata, options)?)?;
    self.targets = groups.into_iter().flat_map(|it| it.flags).collect();
    self.shard = Some(shard);
    Ok(())
  }

  /// Leaves only the test programs of several shards.
  ///
  /// # Errors
  ///
  /// Returns an error when there are fewer groups of programs than shards.
  pub fn take_all(
    &mut self,
    shards: &[Shard],
    options: &BuildOptions,
  ) -> Result<()> {
    let mut targets = Vec::new();

    for shard in shards {
      self.take(*shard, options)?;
      targets.append(&mut self.targets);
    }

    self.targets = targets;
    self.shard = None;
    Ok(())
  }

  /// The number of groups that shards can divide.
  ///
  /// # Errors
  ///
  /// Returns an error when the name of a package is not valid.
  pub fn group_count(&self, options: &BuildOptions) -> Result<usize> {
    Ok(groups(&self.metadata, options)?.len())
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
    let mut settings = Settings::read(&metadata)?;
    settings.function_names |= options.function_names;
    let programs = options.programs();
    let has_names = !programs.is_empty();

    Ok(Self {
      root: metadata.workspace_root.clone().into(),
      settings,
      targets: Vec::new(),
      shard: None,
      programs: has_names.then(|| Digest::of(format!("{programs:?}"))),
      has_marks: OnceLock::new(),
      folder: folder.join(options.folder()).into(),
      metadata,
    })
  }

  /// The packages of the workspace.
  pub fn members(&self) -> Vec<&Package> {
    self.metadata.workspace_packages()
  }

  /// The first source file of each library, program, test, example and
  /// build script in the workspace.
  pub fn targets(&self) -> Vec<String> {
    let members = self.members().into_iter();
    let targets = members.flat_map(|package| &package.targets);
    targets
      .map(|target| relative(&self.root, target.src_path.as_std_path()))
      .collect()
  }

  /// Whether a comment excludes code of the workspace from the selection. It
  /// reads the source files once.
  pub fn has_marks(&self) -> bool {
    *self.has_marks.get_or_init(|| has_mark(self))
  }

  /// Whether the file is in a folder with tests, benches or examples of a
  /// package. No library contains it.
  pub fn is_beside_library(&self, path: &str) -> bool {
    let path = self.root.join(path);
    let members = self.members();
    let mut folders = members.iter().filter_map(|it| it.manifest_path.parent());

    folders.any(|folder| {
      ["tests", "benches", "examples"]
        .iter()
        .any(|name| path.starts_with(folder.as_std_path().join(name)))
    })
  }

  /// What the build contains: the options of the shard, and the first source
  /// file of each target that has no such option.
  pub fn contents(&self) -> Vec<String> {
    let is_divided = |target: &Target| {
      let mut kinds = target.kind.iter();
      kinds.any(|it| matches!(it, TargetKind::Test | TargetKind::Bench))
    };
    let members = self.members().into_iter();
    let targets = members.flat_map(|package| &package.targets);

    targets
      .filter(|it| self.targets.is_empty() || !is_divided(it))
      .map(|it| relative(&self.root, it.src_path.as_std_path()))
      .chain(self.targets.iter().cloned())
      .collect()
  }

  /// The first source file of each crate, with the name of the crate.
  pub fn crates(&self) -> Vec<(String, String)> {
    let members = self.members().into_iter();
    let targets = members.flat_map(|package| &package.targets);
    targets
      .map(|target| {
        let file = relative(&self.root, target.src_path.as_std_path());
        (file, target.name.replace('-', "_"))
      })
      .collect()
  }

  /// The names of the crates that hold only tests, benches or examples. A
  /// library or a program can have the same name, and then it is left out.
  pub fn test_crates(&self) -> HashSet<String> {
    let is_test = |target: &Target| {
      let mut kinds = target.kind.iter();
      kinds.any(|it| {
        matches!(
          it,
          TargetKind::Test | TargetKind::Bench | TargetKind::Example
        )
      })
    };
    let members = self.members().into_iter();
    let targets = members.flat_map(|package| &package.targets);
    let (tests, others): (Vec<_>, Vec<_>) = targets.partition(|it| is_test(it));

    let name = |target: &Target| target.name.replace('-', "_");
    let others: HashSet<_> = others.into_iter().map(name).collect();
    let tests = tests.into_iter().map(name);
    tests.filter(|name| !others.contains(name)).collect()
  }

  /// The names of the crates with macros.
  pub fn macro_crates(&self) -> HashSet<String> {
    let members = self.members().into_iter();
    let targets = members.flat_map(|package| &package.targets);
    targets
      .filter(|it| it.kind.contains(&TargetKind::ProcMacro))
      .map(|it| it.name.replace('-', "_"))
      .collect()
  }

  /// The packages from outside the workspace.
  pub fn dependencies(&self) -> Vec<&Package> {
    let members = &self.metadata.workspace_members;
    let packages = self.metadata.packages.iter();
    packages.filter(|it| !members.contains(&it.id)).collect()
  }

  /// Which package uses which, with the features that Cargo chose.
  ///
  /// # Errors
  ///
  /// Returns an error when Cargo gave no such graph.
  pub fn resolve(&self) -> Result<&Resolve> {
    let resolve = self.metadata.resolve.as_ref();
    resolve.context("Cargo did not resolve the dependencies")
  }

  /// Every manifest of the workspace.
  pub fn manifests(&self) -> Vec<PathBuf> {
    let members = self.members();
    let mut paths: Vec<PathBuf> = members
      .iter()
      .map(|it| it.manifest_path.clone().into())
      .collect();

    paths.push(self.root.join("Cargo.toml"));
    paths.sort();
    paths.dedup();
    paths
  }

  /// The lockfile.
  pub fn lockfile(&self) -> PathBuf {
    self.root.join("Cargo.lock")
  }

  /// The target folder of the project's normal builds.
  pub fn target_folder(&self) -> &Path {
    self.metadata.target_directory.as_std_path()
  }

  /// The name of the folder with all data for this set of build options.
  pub fn data_folder_name(&self) -> String {
    let name = self.folder.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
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

  /// The file that shows that a crate did not compile, in a build that leaves
  /// out the test programs.
  pub fn failure_file(&self) -> PathBuf {
    self.folder.join("failed")
  }

  /// The file with the content that the last build saw. A build of another
  /// shard leaves the programs of this one as they are.
  pub fn contents_file(&self) -> PathBuf {
    self.file_of_shard("contents")
  }

  /// The file with the content that the build of the shared libraries saw. It
  /// exists only while no other build changed the folder.
  pub fn library_contents_file(&self) -> PathBuf {
    self.folder.join("library-contents")
  }

  /// The file with the record of each test.
  pub fn record_file(&self) -> PathBuf {
    self.file_of_shard("record")
  }

  fn file_of_shard(&self, name: &str) -> PathBuf {
    let folder = &self.folder;
    let shard = self.shard.map(|it| format!("-{}", it.file_name()));
    let programs = self.programs.map(|it| format!("-{}", it.short()));
    let [shard, programs] = [shard, programs].map(Option::unwrap_or_default);
    folder.join(format!("{name}{programs}{shard}"))
  }
}

#[cfg(test)]
impl Workspace {
  /// The workspace in a folder.
  pub fn of(folder: &Path) -> Self {
    let mut command = MetadataCommand::new();
    command.current_dir(folder);
    Self::read(&command, &BuildOptions::default()).unwrap()
  }
}
