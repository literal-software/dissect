# Execute

Runs the selected tests and collects what each of them ran. Cargo or nextest
starts this program for each test.

- [`mod.rs`](mod.rs): what other modules use
- [`runner/`](runner/): the side that starts Cargo or nextest
- [`worker/`](worker/): the side that they start
- [`session.rs`](session.rs): the folder through which the two sides talk
