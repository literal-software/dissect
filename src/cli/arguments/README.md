# Arguments

The options of each command. clap reads them, and their comments are the help
text.

- [`mod.rs`](mod.rs): the list of commands, and the options of all of them
- [`common.rs`](common.rs): the options that most commands share
- [`run.rs`](run.rs): `run` and `record`
- [`prepare.rs`](prepare.rs): `machines`, `libraries` and `compile`
- [`inspect.rs`](inspect.rs): `status`, `explain`, `tests`, `report` and
  `untested`
- [`split.rs`](split.rs): `plan` and `merge`
- [`duration.rs`](duration.rs): reads a time such as `2m`
- [`tests/`](tests/): the unit tests, by the name of the tested file
