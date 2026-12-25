# Runner

Lists and runs the tests with one of two programs.

- [`mod.rs`](mod.rs): chooses the program
- [`nextest/`](nextest/): cargo-nextest: one process for each test
- [`cargo_test.rs`](cargo_test.rs): `cargo test`: one process for each test
  program
- [`libtest.rs`](libtest.rs): finds arguments that can leave out tests of a
  program
- [`tests/`](tests/): the unit tests, by the name of the tested file
