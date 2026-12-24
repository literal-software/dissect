# Record

What is known about each test: the functions that it ran when it last passed.

- [`mod.rs`](mod.rs): the record, and how a run updates it
- [`entry.rs`](entry.rs): the entry of one test
- [`snapshot.rs`](snapshot.rs): the state of the project that a result belongs
  to
- [`interner.rs`](interner.rs): one number for each version of a function
- [`trace.rs`](trace.rs): what one run of a test left behind
- [`test_id.rs`](test_id.rs): the name of a test
- [`stored.rs`](stored.rs): the form in a file
- [`tests/`](tests/): the unit tests, by the name of the tested file
