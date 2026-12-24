# Demo

A small billing application with 294 tests. `changes` holds ten example
changes, each with a different effect on the selection.

| Change | Tests | Reason |
| --- | ---: | --- |
| `01-comment` | 0 | The compiled code is the same |
| `02-one-function` | 5 | One function changed |
| `03-constant` | 19 | A constant changed the function that uses it |
| `04-renamed-field` | 7 | A derived `Serialize` changed |
| `05-data-file` | 10 | A rule in `Cargo.toml` says which tests read the file |
| `06-template` | 4 | A file that `include_str!` compiles in |
| `07-new-test` | 1 | A new test has no record |
| `08-broken-rounding` | 57 | A bug: the tests that it breaks are among them |
| `09-tax-rate` | 40 | The tax of an invoice changed, and so do its tests |
| `10-manifest` | 294 | A manifest changed |

To try one:

```bash
cargo dissect run --workspace
git apply --directory=demo changes/03-constant.patch
cargo dissect status --workspace
cargo dissect explain --workspace due_after_2025_01_15
```

The test suite of this repository applies each change, runs every test, and
checks that each test that fails was selected.
