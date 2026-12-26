# Files

The files that a test can read while it runs.

- [`mod.rs`](mod.rs): the digest of each file
- [`walk.rs`](walk.rs): finds the files and leaves out generated folders
- [`readable.rs`](readable.rs): which test can read which files
- [`marks.rs`](marks.rs): whether a comment excludes code from the selection
- [`modules.rs`](modules.rs): the files that a source file declares with `mod`
- [`items.rs`](items.rs): the item that comes after a comment or an attribute
- [`test_code.rs`](test_code.rs): the source code that only tests contain
- [`named/`](named/): the files that the source code names
- [`path.rs`](path.rs): paths in one form for every platform
- [`tests/`](tests/): the unit tests, by the name of the tested file
