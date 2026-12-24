# Shop

A workspace with 18 tests. The tests in [`commands`](../../commands/) change
it.

- [`Cargo.toml`](Cargo.toml): the workspace and its settings
- [`shop/src/`](shop/src/): one language feature in each module
- [`shop/tests/`](shop/tests/): the tests of the crate
- [`shop/data/`](shop/data/): a file that one test reads
- [`shop/build.rs`](shop/build.rs): a build script
- [`labels/`](labels/): a macro crate
- [`units/`](units/): a crate from outside the workspace
