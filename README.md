# cargo-dissect

Run only the tests that your change affects.

```console
$ cargo dissect run
19 of 294 tests to run
  19  billing::terms::due changed (crates/billing/src/terms.rs:11)
```

`cargo dissect` records which functions each test runs. After a change it
compiles the tests, compares the compiled functions with the recorded ones,
and runs the tests that ran a changed function. A test that is new or that
failed last time also runs.

It compares compiled code and not source text. A new comment, a moved
function or a reformatted file selects no test. A changed constant, macro or
derived trait selects the tests whose compiled code it changes.

It uses stable Rust, 1.88 or newer.

## Start

```bash
cargo install --locked cargo-dissect
cargo install --locked cargo-nextest
cargo dissect run
```

`cargo install` compiles the newest release from
[crates.io](https://crates.io/crates/cargo-dissect). To compile the newest
commit of `main` in place of a release, install from the repository:

```bash
cargo install --locked --git https://github.com/literal-software/dissect
```

The first run has no record, so it runs every test. Each later run updates
the records of the tests that it runs.

| Command | What it does |
| --- | --- |
| `cargo dissect run` | Runs the affected tests and updates their records |
| `cargo dissect run --no-record` | Runs them without an update |
| `cargo dissect status` | Shows which tests a run selects, and why |
| `cargo dissect explain <test>` | Shows why one test is selected or skipped |
| `cargo dissect tests <name>` | Lists the tests that ran a function |
| `cargo dissect report` | Lists the slowest tests and the most used functions |
| `cargo dissect untested` | Lists the functions that no recorded test ran |
| `cargo dissect record` | Runs every test and records it again |

Options such as `--workspace`, `--package` and `--features` select what is
built. Each set of these options has its own record. Arguments after `--` go
to the test runner:

```bash
cargo dissect run --workspace -- --no-fail-fast
```

`cargo dissect status --exit-code` ends with the exit code 3 when at least one
test is selected, and with 0 when none is. An error gives 1, and a wrong command
line gives 2. A script can then start a service only when a test needs it:

```bash
code=0; cargo dissect status --exit-code || code=$?
if [ "$code" -eq 3 ]; then docker compose up --detach; fi
```

`cargo dissect explain <test> --exit-code` does the same for the tests that it
finds. Without the option, both commands end with 0 for any selection.

`--timings` prints the time of each phase to stderr when a command ends:

```bash
cargo dissect status --timings
```

[docs/how-it-works.md](docs/how-it-works.md#time-of-each-phase) describes the
phases.

## Which tests run

A test runs when one of these is true:

- It has no record, or it failed last time.
- A function that it ran changed or is gone. Code that a recording cannot
  show counts as a part of the function that uses it. Examples are constants,
  statics, derived traits and generic code from dependencies.
- A file that it can read changed.
- Code that runs before `main` changed.
- A dependency that it uses, or one below that, has another version, source or
  set of features.

Every test runs when the compiler or the build settings change. The profiles,
the features and the version of a package in `Cargo.toml` are build settings.
The lints and the fields that only a registry reads (`keywords`, `categories`,
`documentation`, `publish` and `[badges]`) are not.

Only a pass counts. A test that fails stays selected until it passes.

## Files that tests read

A change to a file that is not Rust source selects no test, unless the code
names the file. A string in the source can name:

- the file: `"data/prices.csv"`, or only `"prices.csv"`
- a folder around it: `"data"`, or the start of `"data/{name}.csv"`

Such a file counts for the tests that can reach the code: their package uses the
package that names it, or they started its program. When only one program in
`tests/` names the file, it counts for the tests of that program.

The snapshots of insta and the failed cases of proptest count for the tests of
their package.

The settings change this:

```toml
[[workspace.metadata.dissect.files]]
paths = ["crates/billing/data/*.csv"]
tests = ["billing::import *"]

[workspace.metadata.dissect]
watch = ["migrations/**"]
ignore = ["**/*.md", "docs/**"]
```

| Setting | What a change to the file selects |
| --- | --- |
| `files` | The tests of the rule |
| `watch` | Every test. `["**"]` watches the whole project |
| `ignore` | No test, although the code names the file |

A rule comes first, then `watch`, then `ignore`. The default of `ignore` has
Markdown files, licences, `.github` and `.sqlx`.

A test has the name `<program> <path>`, as nextest prints it. The program is
the name of the package, and `::` with the name of the file in `tests/`.

A file that is compiled into the code, as with `include_str!`, needs no rule.

## Tests of a function

The record also shows which tests cover the code that you are about to edit:

```console
$ cargo dissect tests billing::export::to_csv
billing::export::to_csv
  billing::export csv_with_a_line
  billing::export csv_without_lines
1 function, 2 tests
```

The name is a part of the path of a function. The command lists each function
that matches, with the tests that ran it when they last passed. A function that
no recorded test ran is not in the list, and neither is code that a recording
cannot show. The record has no functions of a test that failed last time, so a
line at the end counts these tests.

The name can also be the path of a file, such as
`crates/billing/data/drinks.csv`. The command then lists the tests that a change
to the file selects. For a file that is compiled into the code, give the name of
a function in it.

The command compiles nothing. `--json` writes the same answer for scripts.

## Slow tests and expensive changes

The record also shows where the time of the tests goes:

```console
$ cargo dissect report --top 2
Slowest tests
   4.1 s  billing::import large_file
  820 ms  billing::export csv_with_a_line
  and 292 more tests
Functions that the most tests ran
  212 tests  19.4 s  billing::money::parse
   96 tests  11.0 s  <billing::terms::Terms>::due
  and 1,310 more functions
294 tests, 26.3 s in total
```

The first list has the tests with the longest last run. The second list has the
functions that select the most tests when they change. Each line has the number
of these tests and their time, added up. Tests run in parallel, so a run usually
takes less time than this sum.

All functions in the list belong to the workspace, because a recording does not
count the code of dependencies. A function that a comment excludes is in the
list too, although a change to it selects no test. A test that failed last time
has a time and the mark `(failed)`, but the record has no functions of it. With
the `cargo-test` runner, each entry is a whole test program with the name
`<program> *`.

`--top` sets the length of the lists, which is 10 by default. The command
compiles nothing. `--json` writes all tests and functions, with times in
milliseconds.

## Code that selects no test

A comment on its own line excludes the function, the `impl` or the `mod` that
comes next:

```rust
// dissect: ignore
fn log_line(text: &str) {
    eprintln!("{text}");
}
```

A change inside it selects no test, and the tests that ran it stay up to date.
Use it for code whose result no test checks, such as logs. A new name for the
function still selects its tests, because their code changes too. When the
comment is removed, the changes since then count.

The comment does not cover derived traits, constants and statics. In a profile
without debug information, the workspace compiles again after the first comment.

## Functions that no test runs

The records also show the gaps in the tests:

```console
$ cargo dissect untested --workspace
crates/orders/src/refund.rs
  14  orders::refund::partial
  52  <orders::refund::Refund>::cancel

crates/stock/src/count.rs
  31  stock::count::round_up::{closure#0}

3 of 412 functions ran in no recorded test
  counted as run, but changed since then: 2 functions
  failed last time, so not in the record: 1 test
```

The command builds the tests, but it runs none. A text after `untested` limits
the list to the functions whose path or file contains it, such as `refund` or
`crates/stock/`. `--json` writes the list for scripts.

- A function that changed since a test ran it counts as run.
- The record has no functions of a failed test. They are in the list when no
  other test ran them.
- A generic function counts once, and so does a default method of a trait.
- A closure has its own entry only when a test ran the function around it.
- A macro crate runs in the compiler, so a function of it is in the list only
  when code calls it.
- The list leaves out the tests and their helpers, benches, examples, code from
  outside the workspace, and code that a build script or the compiler wrote.
- It also leaves out functions with `// dissect: ignore`, and shows how many of
  them no test ran.

## Crash reports

The test programs do not contain the names of their functions, because the
names are a large part of a program and make each build slower to save and to
unpack. A panic still shows its message, file and line. In a backtrace, the
functions are `<unknown>`.

To see them, run the failed tests again:

```sh
RUST_BACKTRACE=1 cargo dissect run --function-names
```

This compiles the workspace again, but it selects no other tests. In CI, add
`--function-names` to the `options` of the plan. To always keep the names, set
`function-names = true` in `[workspace.metadata.dissect]`, or set
`CARGO_DISSECT_FUNCTION_NAMES=true` on your computer. A debugger and a test that
reads its own backtrace need the names too.

## Test runners

[cargo-nextest](https://nexte.st) is the default. It runs each test in its own
process, so each test has its own record.

`--runner cargo-test`, or `runner = "cargo-test"` in the settings, uses
`cargo test`. It runs the tests of a program together, so `cargo dissect`
selects whole programs. An argument after `--` can leave out tests, for example
a test name, `--skip` or `--list`. The record then stays the same. Options such
as `--nocapture` and `--test-threads` leave out no test, so the run is recorded.
A run with `--include-ignored` has results of its own, because a run without the
ignored tests says nothing about them.

Both leave out doc tests. Run them with `cargo test --doc`.

## Results of two branches

A run can read a second record, such as that of the main branch:

```bash
cargo dissect run --other-record-file main-record
```

A test does not run when it passed on the same code in one of the two records.
A test that failed in the first record always runs. The run writes one record
with the results of both, so the next run needs only that record.

`status`, `plan` and `machines` accept the option too. `--other-records` names
a folder with one file for each shard. The actions use both records without a
setting: see [docs/ci.md](docs/ci.md#where-the-record-comes-from).

## CI

One job builds the tests, selects them and splits them over a few machines. A
small change needs only that job.

### One workflow

Most projects need only this:

```yaml
jobs:
  tests:
    uses: literal-software/dissect/.github/workflows/test.yml@v0
```

It has all the jobs. If your tests run with it, stop here.

### Your own jobs (optional)

Use the three actions in place of that workflow, not next to it, when your tests
need a database, keys or other steps:

```yaml
jobs:
  plan:
    runs-on: ubuntu-latest
    outputs:
      chunks: ${{ steps.plan.outputs.chunks }}
    steps:
      - uses: actions/checkout@v7
      - id: plan
        uses: literal-software/dissect/actions/plan@v0
        with:
          options: --workspace

  run:
    needs: plan
    if: needs.plan.outputs.chunks != '[]'
    runs-on: ubuntu-latest
    strategy:
      fail-fast: false
      matrix:
        chunk: ${{ fromJSON(needs.plan.outputs.chunks) }}
    steps:
      - uses: actions/checkout@v7
      # Start a database or set the keys here.
      - uses: literal-software/dissect/actions/run@v0
        with:
          chunk: ${{ matrix.chunk }}

  save:
    needs: [plan, run]
    if: ${{ !cancelled() }}
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: literal-software/dissect/actions/merge@v0
```

| Action | What it does |
| --- | --- |
| `actions/plan` | Compiles the tests and selects those that the change affects |
| `actions/run` | Runs one part of the plan, without a compiler |
| `actions/merge` | Saves the results for the next run, and fails when a test failed |

For a large workspace, `actions/machines`, `actions/test` and `actions/save`
start as many machines as the change needs, and each of them compiles a share.
[docs/ci.md](docs/ci.md) shows them. It also has the inputs, an example with a
database, and the commands for other CI systems.

### Files that a macro reads

A procedural macro can read a file while a crate compiles, for example each
file of a `migrations` folder. Cargo does not follow such a file. A build
from an earlier commit then keeps the old content after the file changes,
although no source file is different.

So `plan --new-checkout`, `libraries` and `compile` also compare the files
that are not Rust source with the build that they reuse. A changed, new or
deleted file makes crates compile again:

- **In a package:** each crate of the nearest package around the file.
- **In `tests/`, `benches/` or `examples/`:** only the programs of these
  folders. The libraries stay.
- **Outside every package:** each crate of the workspace, but only when
  `watch` names the file.
- **In `ignore`:** no crate.

The tests that ran the changed code are then selected as usual.

## Limits

- **Native libraries:** A dependency that links a library in another language
  counts for each function that calls such a library.
- **Files:** A test that reads Rust source at run time, or a file that is also
  compiled in, needs a rule in the settings.
- **Files that no module declares:** A Rust file that no compiled file declares
  with `mod` counts as a file that any test can read. If no test reads it, add
  it to `ignore`.
- **Paths from other places:** A path that the code calculates, or that comes
  from an environment variable, does not name the file. Add such a file to
  `watch`, or give it a rule.
- **Files that a macro reads:** A build without `--new-checkout` in a folder
  that Cargo already compiled follows the rules of Cargo. There, a build
  script with `cargo::rerun-if-changed` makes Cargo follow the folder. A file
  outside every package needs `watch`. The default of `ignore` has `.sqlx`.
- **Outside services:** A changed database, network service or environment
  variable selects no test.
- **Processes:** A program that a test starts is recorded when it is a part of
  the workspace, also when the test stops it with a signal. It is not recorded
  when the test clears its environment.
- **Panic positions:** The line number in a panic message is not compared.
  A `const` that has only a `.rs` file name and two `u32` numbers looks the
  same, so a change of its numbers selects no test.
- **Cross-compilation:** `--target` is not supported.

Run every test from time to time, for example each night, with
`cargo dissect record`. A selection that depends on recordings cannot know
about these cases.

[docs/how-it-works.md](docs/how-it-works.md) describes the method and how it is
tested. [demo](demo) is a small application with 294 tests and ten example
changes.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or
[MIT](LICENSE-MIT), at your option.
