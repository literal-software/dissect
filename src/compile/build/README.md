# Build

Starts Cargo and collects the result.

- [`mod.rs`](mod.rs): builds the tests and joins the summaries
- [`setup.rs`](setup.rs): the variables of the build, and when to clean it
- [`cargo.rs`](cargo.rs): runs Cargo and reads its messages
- [`marks.rs`](marks.rs): the code that a comment excludes from the selection
- [`program.rs`](program.rs): the test programs
- [`reuse.rs`](reuse.rs): lets Cargo reuse its crates after a new checkout
- [`inputs.rs`](inputs.rs): the crates that a changed file concerns, when Cargo
  does not follow the file
- [`prune.rs`](prune.rs): deletes dependencies that the build no longer uses
- [`libraries.rs`](libraries.rs): compiles only what the test programs share
- [`native.rs`](native.rs): libraries that build scripts compile, for example
  from C
- [`tests/`](tests/): the unit tests, by the name of the tested file
