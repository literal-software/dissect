# Actions

GitHub actions for a workflow of your own. [docs/ci.md](../docs/ci.md) shows
how to use them.

- [`check/`](check/): finds what already passed on the same files
- [`plan/`](plan/): builds the tests and writes the plan
- [`run/`](run/): runs one part of the plan
- [`merge/`](merge/): merges the results and saves the record
- [`passed/`](passed/): notes for `check` that a job passed
