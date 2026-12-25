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

- **`tests / Plan`**: compiles the tests and selects those that the change
  affects. When they fit into one part, it also runs them and saves the
  results, and the other checks are skipped.
- **`tests / Run (1)`**: one check for each part.
- **`tests / Save`**: saves the results for the next run, and fails when a test
  failed or did not run. Its name is the same for any number of parts, so a
  branch rule can require it. It is skipped only when every test passed in
  `Plan` or in an earlier run on the same files.

| Input | Meaning | Default |
| --- | --- | --- |
| `options` | Options for `cargo dissect` | `--workspace` |
| `target-time` | How long the tests of one job may take, added up | `2m` |
| `max-jobs` | The highest number of jobs | `8` |
| `all` | Run every test | `false` |
| `skip-tested` | Do nothing in a pull request when the tests passed on the same files before | `true` |
| `ignore` | Files that no build and no test reads, for `skip-tested`. One Git pattern on each line | none |
| `runs-on` | The runner of every job | `ubuntu-latest` |

`Plan` first looks for an earlier run that passed on the same files in the last
14 days, on any branch. When there is one, it stops after a few seconds. Set
`skip-tested: false` to turn this off. The run then selects tests as usual, and
`all: true` runs every test.

## Your own jobs (optional)

The ready-made workflow is enough for most projects. Use the three actions in
place of it when the tests need a service or a key:

```yaml
jobs:
  plan:
    name: Plan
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
    name: Run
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
    name: Save
    needs: [plan, run]
    if: ${{ !cancelled() }}
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: literal-software/dissect/actions/merge@v0
```

- **`plan`** restores the record from the cache, compiles the tests once and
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

### Compile on several machines

When the job of `plan` takes too long because of the compiler, divide the test
programs over several machines. Each machine is a job with a `shard`:

```yaml
jobs:
  tests:
    name: Test
    runs-on: ubuntu-latest
    strategy:
      fail-fast: false
      matrix:
        shard: [1, 2, 3]
    steps:
      - uses: actions/checkout@v7
      # Start a database or set the keys here.
      - uses: literal-software/dissect/actions/plan@v0
        with:
          options: --workspace
          shard: ${{ matrix.shard }}/${{ strategy.job-total }}
```

Each job compiles its programs, runs those of its tests that the change affects
and saves its own results. No job of `run` or `merge` is necessary.

- **Machine time:** each job compiles the libraries that its programs use, so
  all jobs together take longer than one. Use the fewest machines that are fast
  enough.
- **Cache:** each job keeps a build folder of its own.
- **Balance:** the size of the source files decides which machine gets a
  program, so that the machines have about the same work.
- **Another number of machines:** programs move to other machines, which have
  no record of them. Their tests run once more.
- **`required-features`:** Cargo reports an error when a test program needs a
  feature that the options do not enable.
- **Programs of other packages:** a job compiles only the programs of the
  packages whose tests in `tests/` it has. A test that starts a program of
  another package does not find it.

### Choose the machines and skip what already passed

A small job in front of the others chooses the number of machines. It also
leaves out those that already passed on the same files:

```yaml
jobs:
  check:
    name: Check
    runs-on: ubuntu-latest
    outputs:
      shards: ${{ steps.check.outputs.shards }}
      key: ${{ steps.check.outputs.key }}
    steps:
      - uses: actions/checkout@v7
      - id: check
        uses: literal-software/dissect/actions/check@v0
        with:
          ignore: |
            docs/**

  tests:
    name: Test
    needs: check
    if: needs.check.outputs.shards != '[]'
    runs-on: ubuntu-latest
    strategy:
      fail-fast: false
      matrix:
        shard: ${{ fromJSON(needs.check.outputs.shards) }}
    steps:
      - uses: actions/checkout@v7
      - uses: literal-software/dissect/actions/plan@v0
        with:
          options: --workspace
          shard: ${{ matrix.shard }}
      - uses: literal-software/dissect/actions/passed@v0
        with:
          key: ${{ needs.check.outputs.key }}
          shard: ${{ matrix.shard }}
```

- **Number of machines:** one for each 100 tests of the project, and at most 8.
  `tests-per-shard` and `max-shards` change this, and `shards: 3` sets a fixed
  number. There are never more machines than test programs.
- **All tests count:** the number is chosen before anything is compiled, so it
  does not depend on the change. A number that changed with each pull request
  would also move the programs to machines without a build and a record of them.
- **Same files:** the check compares all files of the commit, except those of
  `ignore`. A shard is skipped when it passed on the same files in the last 14
  days, on any branch. After a failure, only the shards that failed start again.
- **Turn it off:** `skip-tested: false` on `check` starts every shard. An
  expression turns it off for some runs only, for example for a pull request
  with a label:
  `skip-tested: ${{ !contains(github.event.pull_request.labels.*.name, 'no-skip') }}`.
- **Run again:** the button "Re-run all jobs" of GitHub starts every shard too,
  because GitHub hides the notes of the run that it repeats.
- **`name`:** two jobs that test the same files with other options need two
  names. Otherwise the check takes one for the other.
- **`ignore`:** name only files that no build and no test reads. A file in
  `include_str!` is part of a build.
- **Pull requests only:** each other event starts every shard. The main branch
  then takes over the records of the pull request and runs none of its tests
  again.
- **One machine:** no job in front is necessary. Use `check` as a step before
  `plan`, as the ready-made workflow does.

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
keeps it in the cache.

In a job with several plans, the first one gets `cache: restore` and the last
one `cache: save`. A plan between them gets `cache: "false"`.

## Where the record comes from

GitHub lets a pull request read the caches of its base branch. A new branch
therefore starts with the record of `main`.

`main` cannot read the cache of a pull request. For this reason, `merge` also
keeps the record as an artifact, and `plan` looks for it when `main` gets the
commit of a merged pull request. The tests that the pull request ran do not
run again. When `main` did not move in between, `plan` builds nothing. This
needs two permissions:

```yaml
permissions:
  contents: read
  actions: read
  pull-requests: read
```

Without them, or for a pull request from a fork, the record comes from the
cache of `main`.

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

The actions call these commands:

```bash
cargo dissect plan --target-time 2m --max-jobs 8 --out dissect-plan
cargo dissect run --plan dissect-plan --chunk 1
cargo dissect merge --plan dissect-plan
```

1. Copy `dissect-plan` from the first machine to the others.
   `dissect-plan/plan.json` lists the parts.
2. Run one part on each machine. It writes `dissect-plan/results-<number>`.
3. Copy the results into `dissect-plan` on the last machine and merge them.
4. Keep the record between runs. `--record-file` sets its place.
