# Project

Everything that is known without a build.

- [`mod.rs`](mod.rs): what other modules use
- [`workspace/`](workspace/): the packages, the folders and the build options
- [`settings/`](settings/): the settings in `Cargo.toml`
- [`files/`](files/): the files that a test can read
- [`dependencies/`](dependencies/): the crates from outside the workspace
- [`environment.rs`](environment.rs): the compiler and the build settings
- [`manifest.rs`](manifest.rs): the parts of a `Cargo.toml` that every test
  depends on
- [`tests/`](tests/): the unit tests, by the name of the tested file
