# Fingerprint

Gives each compiled function one digest. A digest differs when the behavior of
the function can differ.

- [`mod.rs`](mod.rs): what other modules use
- [`ir/`](ir/): reads the LLVM IR of a crate
- [`index/`](index/): joins all crates of a build
- [`summary.rs`](summary.rs): the types that `ir` gives to `index`
- [`digest.rs`](digest.rs): the hash
- [`symbol.rs`](symbol.rs): mangled names
- [`tests/`](tests/): the unit tests, by the name of the tested file
