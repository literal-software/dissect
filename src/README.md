# Source

The code of `cargo-dissect`. Each folder is one module. The unit tests of
`name.rs` are in `tests/name.rs`. Those of a `mod.rs` have the name of its
folder.

- [`main.rs`](main.rs): the program
- [`lib.rs`](lib.rs): finds out which part the program has: command, wrapper or
  worker
- [`cli/`](cli/): the commands and their options
- [`project/`](project/): the workspace, its settings and its files
- [`compile/`](compile/): the instrumented build and the wrapper around rustc
- [`fingerprint/`](fingerprint/): one digest for each compiled function
- [`execute/`](execute/): runs the tests and records them
- [`profile/`](profile/): reads which functions ran
- [`record/`](record/): what is known about each test
- [`select/`](select/): decides which tests a change affects
- [`coverage/`](coverage/): finds the functions that no recorded test ran
- [`forecast/`](forecast/): estimates before a build how many tests a change
  affects
- [`plan/`](plan/): splits a run over several machines
- [`report/`](report/): writes the results for people and scripts
- [`process.rs`](process.rs): exit codes of started programs
- [`storage.rs`](storage.rs): compressed files with typed content
- [`timings.rs`](timings.rs): the time of each phase of a command
- [`tests/`](tests/): the unit tests, by the name of the tested file
