# How it works

## Build

`cargo dissect` starts Cargo with itself as the compiler wrapper of the
workspace crates. The wrapper adds these options to each call of `rustc`:

- `-Cinstrument-coverage`, so that each function counts its runs.
- `--emit=llvm-ir`, to write the LLVM IR of the crate.
- `-Ccodegen-units=16`, so that LLVM compiles the crate in parallel. An
  optimized build gets one unit, because LLVM inlines code inside a unit: with
  several units, one change could move other code.
- `-Cdebuginfo=line-tables-only`, to know the line of each function. A profile
  without debug information gets them only when the workspace has a
  `// dissect: ignore` comment. Without them, `cargo dissect explain` shows no
  lines, and the build is faster.
- The options of the continuous mode, so that the counts of a function stay
  when a signal stops its program. On Linux this is
  `-Cllvm-args=-runtime-counter-relocation`. On macOS the linker starts each
  profile section of a program or of a dynamic library at a page.

The wrapper reads the IR and keeps a summary: one digest for each function and
constant, and the names that it refers to. Then it deletes the IR. Cargo
decides which crates to compile again, so an unchanged crate keeps its
summary. This build has its own folder, `target/dissect`, and does not disturb
your other builds.

A digest leaves out the parts that do not change the result of a test:

- metadata and coverage counters
- the numbers of unnamed constants
- the positions in panic messages
- the crate hashes in symbol names
- the linkage, which depends on the codegen units

## Record

The test runner starts each test through `cargo dissect`, which gives the test
its own profile file. After the test, the file shows which functions ran, also
in threads and in child processes. The record keeps their names and digests.

A process writes its counts into its file while it runs. So a program that
the test stops with a signal, such as a server, is in the record too. On
Linux, a test program without a counted function cannot do this. It has no
test, and it writes its file when it ends.

Coverage counts the functions that you write. It does not count derived code,
constants, or generic code from a dependency. For each counted function,
`cargo dissect` follows the references to such items and adds their digests to
the digest of the function. When a derived `Debug` changes, each function that
uses it changes too.

A dependency is such an item too, with one digest for its version, its source,
its features and all crates below it. A function uses a dependency when it
refers to a name from that crate that no crate of the workspace defines. The
result of a macro is a part of the code that calls it, so a macro crate needs
no digest.

Cargo gives a crate another identity when one of its dependencies changes, and
rustc puts this identity into each `TypeId`. The wrapper passes an identity
that stays the same, so code that does not use the dependency keeps its
digest.

A record file that is damaged, or from a newer version of `cargo-dissect`,
counts as an empty record. The command prints a warning, and every test runs.
The next run that records its results replaces the file.

## Compare

A test is affected when a function in its record has another digest now, or no
longer exists. New code needs no rule of its own: a test can only reach a new
function through a function that changed.

The records belong to tests, not to a commit. A run replaces the records of
the tests that it ran. The others stay correct, because nothing that they used
changed.

When every test is up to date, the record also keeps one digest of the whole
state: the files, the dependencies, the compiler and the build options. The
next `cargo dissect run` on the same state builds nothing and prints "Nothing
changed". Other packages, features or another profile are another state, so
that run builds and compares.

## Safety

A tool that skips tests must not skip one that would fail. The repository
checks this in three ways:

- [`selection.rs`](../tests/commands/selection.rs) changes one thing at a time
  in a sample project: a constant, a static, a macro, a default method, a
  destructor, generated code and others. It compares the selection with the
  tests that use the changed code.
- [`demo.rs`](../tests/commands/demo.rs) applies each change in
  [`demo/changes`](../demo/changes), runs every test, and checks that each test
  that fails was selected.
- The same file puts bugs into the demo, one after another, and makes the same
  check. More than a hundred of them break a test. CI runs it once a week.
