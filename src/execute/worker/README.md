# Worker

Runs one test program and records it.

- [`mod.rs`](mod.rs): starts the test program
- [`purpose.rs`](purpose.rs): decides whether to record, forward or skip it
- [`recording.rs`](recording.rs): writes the trace of a test
- [`counters.rs`](counters.rs): finds out whether a program has counters
- [`tests/`](tests/): the unit tests, by the name of the tested file
