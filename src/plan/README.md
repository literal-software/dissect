# Plan

Splits a run over several machines.

- [`mod.rs`](mod.rs): what other modules use
- [`state.rs`](state.rs): the plan in a file
- [`bundle.rs`](bundle.rs): the build, its tests and their parts
- [`chunk.rs`](chunk.rs): divides the tests by their times
- [`machines.rs`](machines.rs): divides the shards over machines
- [`document.rs`](document.rs): `plan.json`, for scripts and CI systems
- [`tests/`](tests/): the unit tests, by the name of the tested file
