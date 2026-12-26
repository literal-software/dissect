# Commands

Each test copies a sample project, changes it and runs a command.

- [`main.rs`](main.rs): the list of modules
- [`support.rs`](support.rs): the copy of a sample project
- [`lifecycle.rs`](lifecycle.rs): several runs of one project
- [`lookup.rs`](lookup.rs): the tests of a function or a file
- [`report.rs`](report.rs): the slowest tests and the most used functions
- [`selection.rs`](selection.rs): one change and the tests that it selects
- [`exit.rs`](exit.rs): the exit code of `status` and `explain`
- [`split.rs`](split.rs): `plan`, `run --chunk` and `merge`
- [`shard.rs`](shard.rs): several machines that compile at the same time
- [`machines.rs`](machines.rs): the choice of the machines before a build
- [`branches.rs`](branches.rs): the records of two branches together
- [`timings.rs`](timings.rs): the time of each phase of a command
- [`untested.rs`](untested.rs): the functions that no recorded test ran
- [`demo.rs`](demo.rs): checks on the demo that no test is missed
