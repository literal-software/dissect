# Workspace

The Cargo workspace.

- [`mod.rs`](mod.rs): its packages and folders
- [`options.rs`](options.rs): the Cargo options that select what is built
- [`targets.rs`](targets.rs): the test programs, and the option that selects
  each of them
- [`effort.rs`](effort.rs): estimates how long a test program compiles
- [`shard.rs`](shard.rs): divides the test programs over several machines
- [`tests/`](tests/): the unit tests, by the name of the tested file
