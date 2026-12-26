# Report

Writes decisions, lookups and rankings for people and for scripts.

- [`mod.rs`](mod.rs): what other modules use
- [`summary.rs`](summary.rs): the overview of a selection
- [`explanation.rs`](explanation.rs): the decision for one test
- [`json.rs`](json.rs): all decisions as JSON
- [`lookup.rs`](lookup.rs): the tests of a function or a file
- [`ranking.rs`](ranking.rs): the slowest tests and the functions with the most
  tests
- [`untested.rs`](untested.rs): the functions that no recorded test ran
- [`words.rs`](words.rs): a reason, a number or a time in words
- [`tests/`](tests/): the unit tests, by the name of the tested file
