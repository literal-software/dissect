# Split runs

The commands that spread a run over several machines.

- [`mod.rs`](mod.rs): the name of a result file
- [`plan.rs`](plan.rs): `plan`: builds, selects and writes the plan
- [`chunk.rs`](chunk.rs): `run --chunk`: runs one part
- [`merge.rs`](merge.rs): `merge`: puts all results into the record
- [`verdict.rs`](verdict.rs): whether all parts passed
