# Files

The files that a test can read while it runs.

- [`mod.rs`](mod.rs): the digest of each file
- [`walk.rs`](walk.rs): finds the files and leaves out generated folders
- [`readable.rs`](readable.rs): which test can read which files
- [`path.rs`](path.rs): paths in one form for every platform
- [`tests/`](tests/): the unit tests, by the name of the tested file
