# nextest

Lists and runs the tests with cargo-nextest.

- [`mod.rs`](mod.rs): starts nextest
- [`listing.rs`](listing.rs): reads its list of tests
- [`filter.rs`](filter.rs): writes the filter expressions for a selection
- [`archive.rs`](archive.rs): packs the compiled tests and runs them on another
  machine
- [`tests/`](tests/): the unit tests, by the name of the tested file
