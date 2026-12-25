# Coverage

Finds the functions of a build that no recorded test ran.

- [`mod.rs`](mod.rs): what other modules use
- [`instances.rs`](instances.rs): the compiled functions, and those that the
  compiler left out
- [`product.rs`](product.rs): leaves out the functions of the tests and the
  code from outside the workspace
- [`ran.rs`](ran.rs): which functions the recorded tests ran
- [`functions.rs`](functions.rs): one entry for each function of
  the source
- [`untested.rs`](untested.rs): the answer, and the facts about its tests
- [`path.rs`](path.rs): the parts of a readable path
- [`tests/`](tests/): the unit tests, by the name of the tested file
