# Forecast

Estimates before a build how many tests a change affects. The estimate decides
how many machines start.

- [`mod.rs`](mod.rs): compares the record with the files of the project
- [`places.rs`](places.rs): finds the source file of a function from its name
- [`readers.rs`](readers.rs): the tests that can read a file
- [`unknown.rs`](unknown.rs): counts the tests that have no record yet
- [`tests/`](tests/): the unit tests, by the name of the tested file
