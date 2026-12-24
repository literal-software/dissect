# Profile

Reads a `.profraw` file, which the LLVM runtime writes when a test ends.

- [`mod.rs`](mod.rs): what other modules use
- [`header.rs`](header.rs): the versions and sizes in the header
- [`raw.rs`](raw.rs): the functions whose counters are above zero
- [`tests/`](tests/): the unit tests, by the name of the tested file
