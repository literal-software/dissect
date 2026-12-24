# Select

Compares the record with the build and decides which tests run.

- [`mod.rs`](mod.rs): what other modules use
- [`changes.rs`](changes.rs): what changed since a test passed
- [`decision.rs`](decision.rs): the decision for one test, and the reason
- [`selection.rs`](selection.rs): the decisions for all tests
- [`tests/`](tests/): the unit tests, by the name of the tested file
