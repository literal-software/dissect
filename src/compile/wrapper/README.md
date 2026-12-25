# Wrapper

Runs in place of rustc for each workspace crate.

- [`mod.rs`](mod.rs): adds the options, runs rustc and writes the summary
- [`invocation.rs`](invocation.rs): reads the command line of rustc
- [`continuous.rs`](continuous.rs): the options that keep the counters of a
  program that a signal stops
- [`crate_id.rs`](crate_id.rs): gives a crate the same identity in every build
- [`ir_files.rs`](ir_files.rs): finds, reads and deletes the LLVM IR that rustc
  writes
- [`dependencies.rs`](dependencies.rs): reads the list of source files that
  rustc writes
- [`tests/`](tests/): the unit tests, by the name of the tested file
