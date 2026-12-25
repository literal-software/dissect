# Commands

Each test copies a sample project, changes it and runs a command.

- [`main.rs`](main.rs): the list of modules
- [`support.rs`](support.rs): the copy of a sample project
- [`lifecycle.rs`](lifecycle.rs): several runs of one project
- [`selection.rs`](selection.rs): one change and the tests that it selects
- [`split.rs`](split.rs): `plan`, `run --chunk` and `merge`
- [`shard.rs`](shard.rs): several machines that compile at the same time
- [`machines.rs`](machines.rs): the choice of the machines before a build
- [`branches.rs`](branches.rs): the records of two branches together
- [`demo.rs`](demo.rs): checks on the demo that no test is missed
