# Tests

Tests of the whole program. The unit tests are next to the code in `src`.
The package on crates.io does not have this folder, because a package cannot
contain the sample projects.

- [`check.rs`](check.rs): runs the script of `actions/check`
- [`commands/`](commands/): runs the commands on sample projects
- [`fixtures/`](fixtures/): the sample projects
- [`readmes.rs`](readmes.rs): checks that each README names every file of its
  folder
- [`save.rs`](save.rs): runs the script of `actions/save`
