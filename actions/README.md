# Actions

GitHub actions for a workflow of your own. [docs/ci.md](../docs/ci.md) shows
how to use them.

- [`check/`](check/): finds what already passed on the same files
- [`plan/`](plan/): builds the tests and writes the plan
- [`machines/`](machines/): chooses the machines for a change and compiles the
  packages from outside the workspace
- [`test/`](test/): compiles the test programs of one machine and runs the
  affected tests
- [`save/`](save/): saves the results of all machines and deletes the files that
  they replace
- [`run/`](run/): runs one part of the plan
- [`merge/`](merge/): merges the results and saves the record
- [`passed/`](passed/): notes for `check` that a job passed
