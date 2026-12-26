# CI

## The ready-made workflow

```yaml
name: Tests

on:
  pull_request:
  push:
    branches: [main]
  schedule:
    - cron: "0 3 * * *"

permissions:
  contents: read
  actions: read
  pull-requests: read

jobs:
  tests:
    uses: literal-software/dissect/.github/workflows/test.yml@v0
    with:
      options: --workspace --all-features
      all: ${{ github.event_name == 'schedule' }}
```

The nightly run selects every test, as a check on the records.

The run shows these checks:

- **`tests / plan`**: compiles the tests and selects those that the change
  affects. When they fit into one part, it also runs them and saves the
  results, and the other checks are skipped.
- **`tests / run (1)`**: one check for each part.
- **`tests / save`**: saves the results for the next run, and fails when a test
  failed or did not run. Its name is the same for any number of parts, so a
  branch rule can require it. It is skipped only when every test passed in
  `plan` or in an earlier run on the same files.

| Input | Meaning | Default |
| --- | --- | --- |
| `options` | Options for `cargo dissect` | `--workspace` |
| `target-time` | How long the tests of one job may take, added up | `2m` |
| `max-jobs` | The highest number of jobs | `8` |
| `all` | Run every test | `false` |
| `skip-tested` | Do nothing in a pull request when the tests passed on the same files before | `true` |
| `ignore` | Files that no build and no test reads, for `skip-tested`. One Git pattern on each line | none |
| `runs-on` | The runner of every job | `ubuntu-latest` |

`plan` first looks for an earlier run that passed on the same files in the last
14 days, on any branch. When there is one, it stops after a few seconds. Set
`skip-tested: false` to turn this off. The run then selects tests as usual, and
`all: true` runs every test.

## Your own jobs (optional)

The ready-made workflow is enough for most projects. Use the three actions in
place of it when the tests need a service or a key:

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
    services:
      postgres:
        image: postgres:18
        env:
          POSTGRES_PASSWORD: postgres
        ports: ["5432:5432"]
    steps:
      - uses: actions/checkout@v7
      - uses: literal-software/dissect/actions/run@v0
        with:
          chunk: ${{ matrix.chunk }}
        env:
          DATABASE_URL: postgres://postgres:postgres@localhost/postgres

  tests:
    needs: [plan, run]
    if: ${{ !cancelled() }}
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: literal-software/dissect/actions/merge@v0
```

- **`plan`** restores the records from the cache, compiles the tests once and
  writes the plan. The summary page of the run shows how many tests are
  selected, and why.
- **`run`** runs one part from the compiled tests. It compiles nothing.
- **`merge`** saves the results of all parts, also when a test failed. It fails
  when a test failed or did not run.

Only `plan` uses the dependencies of the project. The jobs of `run` and `merge`
need no key for a private dependency.

### Small changes in one job

The tests of a small change take less time than the start of another machine.
With `run-here: true`, `plan` runs them itself when they fit into one part. The
job of `plan` then needs the same services and keys as the job of `run`. Skip
the job of `merge` when `plan` did all the work:

```yaml
  plan:
    outputs:
      chunks: ${{ steps.plan.outputs.chunks }}
      finished: ${{ steps.plan.outputs.finished }}
    steps:
      - uses: actions/checkout@v7
      - id: plan
        uses: literal-software/dissect/actions/plan@v0
        with:
          run-here: true

  tests:
    if: ${{ !cancelled() && needs.plan.outputs.finished != 'true' }}
```

### Large workspaces: compile on several machines

When one machine compiles the tests for too long, use `machines`, `test` and
`save` in place of the three actions above:

```yaml
permissions:
  contents: read
  actions: read
  pull-requests: read

env:
  # Both jobs must compile with the same settings.
  CARGO_PROFILE_DEV_DEBUG: "false"

jobs:
  tested:
    runs-on: ubuntu-latest
    outputs:
      untested: ${{ steps.check.outputs.shards != '[]' }}
      key: ${{ steps.check.outputs.key }}
    steps:
      - uses: actions/checkout@v7
      - id: check
        uses: literal-software/dissect/actions/check@v0

  plan:
    needs: tested
    if: needs.tested.outputs.untested == 'true'
    runs-on: ubuntu-latest
    permissions:
      contents: read
      actions: write
      pull-requests: read
    outputs:
      machines: ${{ steps.plan.outputs.machines }}
      libraries: ${{ steps.plan.outputs.libraries }}
    steps:
      - uses: actions/checkout@v7
      - id: plan
        uses: literal-software/dissect/actions/machines@v0
        with:
          options: --workspace
      # No machine starts, so the tests pass on these files.
      - if: steps.plan.outputs.machines == '[]'
        uses: literal-software/dissect/actions/passed@v0
        with:
          key: ${{ needs.tested.outputs.key }}

  test:
    needs: plan
    if: needs.plan.outputs.machines != '[]'
    runs-on: ubuntu-latest
    strategy:
      fail-fast: false
      matrix:
        machine: ${{ fromJSON(needs.plan.outputs.machines) }}
    steps:
      - uses: actions/checkout@v7
      # Start a database or set the keys here.
      - uses: literal-software/dissect/actions/test@v0
        with:
          options: --workspace
          machine: ${{ matrix.machine }}
          libraries: ${{ needs.plan.outputs.libraries }}

  save:
    needs: [tested, plan, test]
    if: >-
      ${{ !cancelled() && needs.tested.result == 'success'
      && (needs.plan.result == 'success' && needs.plan.outputs.machines != '[]'
      || needs.plan.result != 'failure' && github.event_name == 'push') }}
    runs-on: ubuntu-latest
    permissions:
      contents: read
      actions: write
      pull-requests: read
    steps:
      - uses: actions/checkout@v7
      - uses: literal-software/dissect/actions/save@v0
        with:
          machines: ${{ needs.plan.outputs.machines }}
      - if: needs.test.result == 'success'
        uses: literal-software/dissect/actions/passed@v0
        with:
          key: ${{ needs.tested.outputs.key }}
```

- **`check`** runs before all other jobs. When the tests passed on the same
  files before, no other job starts a test. `skip-tested: false` turns it off.
- **`machines`** chooses the number of machines before anything is compiled. It
  also finds the last saved build of all that the test programs share: the
  packages from outside the workspace, its libraries and its programs. It
  compiles this build when none exists for the same outside packages.
- **`test`** takes this build. It compiles the crates that changed since then
  and its share of the test programs, and runs the affected tests. A crate
  also counts as changed when another file of its package changed, because a
  macro can read such a file. The README has the rules.
- **`save`** joins the results of all machines for the next run. After a merge
  that starts no machine, it saves the results of the pull request.

Run this workflow also on each push to `main` and on a schedule:

- **After a push**, `main` has the results, and new pull requests start with
  them.
- **In a nightly run**, `machines` saves a new build when a library changed. A
  push also does this, but `check` skips most merges. Without a schedule, pull
  requests can compile more and more crates.

`machines` starts one machine for each 100 affected tests, and at most 8.
`tests-per-machine` and `max-machines` change this. When nothing changed, no
machine starts.

The number is an estimate, because the exact selection needs the compiled code.
A test counts when it ran a function from a changed file. Each machine then
selects its tests exactly. An update of a dependency counts every test.

The test programs are divided into `max-machines` shards, and each machine gets
one or more of them. The division stays the same when the number of machines
changes, so every shard finds its results. Another value of `max-machines` runs
the tests once more.

A machine compiles only the programs of its shards. A test that starts a
program of another package does not find it, unless a test of that package is in
the same shard.

The two jobs need the same compiler and the same `CARGO_PROFILE_*` and
`RUSTFLAGS` variables. Otherwise the results of earlier runs do not count.

A set of options can name its test programs, as in
`-p api --lib --test routes`. No other program of the packages is then
compiled.

### Skip what already passed

`check` finds an earlier run that passed on the same files in the last 14 days,
on any branch. `passed` leaves the note for it, as the example above shows. The
[ready-made workflow](../.github/workflows/test.yml) has both.

```yaml
      - id: check
        uses: literal-software/dissect/actions/check@v0
        with:
          ignore: |
            docs/**
```

- **Turn it off:** `skip-tested: false` starts the tests every time.
- **`name`:** two jobs that test the same files with other options need two
  names. Otherwise the check takes one for the other.
- **`ignore`:** name only files that no build and no test reads. A file in
  `include_str!` is part of a build.
- **After a merge:** the files are those of the pull request when `main` did not
  move, so no test starts. Run `save` then too, because it saves the results of
  the pull request for the others.
- **Nightly and manual runs** start the tests every time.
- **Run again:** the button "Re-run all jobs" of GitHub tests again, because
  GitHub hides the notes of the run that it repeats.

It needs the permission `actions: read`.

### Several sets of options

A project with several sets of options gives each of them a `name`, and uses
the same name in all three actions.

## What a plan compiles

`plan` starts from the build folder of the newest run on `main`. It compiles
the crates whose files changed since then, and the crates that use them. An
update of a dependency compiles only this dependency and its users. Crates that
the build no longer uses are deleted, so the folder does not grow.

Only runs on `main` save the folder, and only after a build. GitHub keeps 10 GB
of caches for a repository and deletes the oldest ones first.

`plan` downloads `cargo-dissect` itself from a release. When no release was
built from exactly the source of the action, `plan` compiles the program and
keeps it in the cache. [`release.md`](release.md) describes the releases.

In a job with several plans, the first one gets `cache: restore` and the last
one `cache: save`. A plan between them gets `cache: "false"`.

## Where the record comes from

A run reads two records, and a test does not run when it passed on the same
code in one of them:

- **A pull request** has a record of its own and reads that of its base branch.
  When another pull request merges, the tests of that change do not run again
  here.
- **A push to `main`** reads the record of `main` and that of the merged pull
  request.

A test that failed in the first of the two records always runs again.

The run saves one record with the results of both. It saves this record only
for its own branch, so an open pull request does not change what others read.

GitHub lets a pull request read the caches of its base branch, but `main`
cannot read the cache of a pull request. For this reason, `merge` and `save`
also keep the record of a pull request as an artifact, and the first job looks
for it when `main` gets the commit of a merged pull request. This needs two
permissions:

```yaml
permissions:
  contents: read
  actions: read
  pull-requests: read
```

Without them, or after the merge of a pull request from a fork, `main` uses
only its own record.

## How long GitHub keeps the files

| File | Time |
| --- | --- |
| The compiled tests and the results that go from job to job | 1 day |
| The results of a pull request, and the notes of `check` | 14 days |
| Caches | Until GitHub needs the space, or 7 days without use |

GitHub cannot write into the file of an earlier run. So `machines` stores a new
build and `save` stores new results. Each one then deletes the files that it
replaces on the same branch. This needs the permission `actions: write` in these
two jobs only. Without it, the files stay until they expire.

## How a run is split

`plan` adds up the recorded time of the selected tests and makes one part for
each `target-time`, up to `max-jobs`. The parts take about the same time.

Tests that must run on one machine, for example because they share an account,
get a rule in `Cargo.toml`:

```toml
[workspace.metadata.dissect]
together = [["my-crate::api accounts::*"]]
```

## Other CI systems

The first three actions call these commands:

```bash
cargo dissect plan --target-time 2m --max-jobs 8 --out dissect-plan
cargo dissect run --plan dissect-plan --chunk 1
cargo dissect merge --plan dissect-plan
```

1. Copy `dissect-plan` from the first machine to the others.
   `dissect-plan/plan.json` lists the parts.
2. Run one part on each machine. It writes `dissect-plan/results-<number>`.
3. Copy the results into `dissect-plan` on the last machine and merge them.
4. Keep the record between runs. `--record-file` sets its place, and
   `--other-record-file` names a second one, such as that of the main branch.

For several machines that compile, the commands are these:

```bash
cargo dissect machines --max-machines 8 --records records --out machines.json
cargo dissect libraries
cargo dissect compile 1/8 4/8
cargo dissect run --shard 1/8 --records records
```

1. Run `machines` on the first machine. `machines.json` lists the shards of each
   machine.
2. Run `libraries`, and copy `target/dissect`, `records` and the program to the
   others. The project and the program need the same path on each machine. Keep
   `target/dissect` for the next run.
3. Run `compile` with all shards of a machine, and then `run` for each of them.
4. Copy the changed files in `records` back, and keep the folder between runs.
   `--other-records` names a second folder for `machines` and `run`.
