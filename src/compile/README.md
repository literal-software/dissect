# Compile

Builds the tests with coverage and keeps a summary of each crate. Cargo starts
this program in place of rustc.

- [`mod.rs`](mod.rs): what other modules use
- [`build/`](build/): the side that starts Cargo
- [`wrapper/`](wrapper/): the side that Cargo starts
- [`summaries.rs`](summaries.rs): the files that the wrapper writes and the
  build reads
