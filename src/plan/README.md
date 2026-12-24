# Plan

Splits a run over several machines.

- [`mod.rs`](mod.rs): what other modules use
- [`bundle.rs`](bundle.rs): the files that go to the other machines
- [`chunk.rs`](chunk.rs): divides the tests by their times
- [`document.rs`](document.rs): `plan.json`, for scripts and CI systems
- [`tests/`](tests/): the unit tests, by the name of the tested file
