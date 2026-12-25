# IR

Reads the textual LLVM IR of one crate, line by line.

- [`mod.rs`](mod.rs): what other modules use
- [`reader.rs`](reader.rs): sorts the lines into functions, globals and
  metadata
- [`tokens.rs`](tokens.rs): splits a line and leaves out what does not count
- [`metadata.rs`](metadata.rs): the source line of each function
- [`uncalled.rs`](uncalled.rs): the functions without code, from the
  coverage map
- [`items/`](items/): hashes functions and globals
- [`tests/`](tests/): the unit tests, by the name of the tested file
