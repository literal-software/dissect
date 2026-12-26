# Releases

A release has a tag `vX.Y.Z` and one program for each of three platforms. The
actions download that program, so their users compile nothing.

## The version

`version` in `Cargo.toml` is the version of the program, and the tag has the
same number. While the first number is 0:

- A new command or a new option gets the next second number: 0.1.0, then
  0.2.0. So does a change after which the old records or caches are not used.
- A release with corrections only gets the next third number: 0.2.0, then
  0.2.1.

## How an action finds its program

`actions/plan/install.sh` reads the version from the `Cargo.toml` of its own
commit. `actions/plan/digest.sh` makes one digest of `Cargo.toml`, `Cargo.lock`
and `src`. The address of the download has both:

```text
releases/download/v<version>/cargo-dissect-<digest>-<system>-<processor>.tar.gz
```

When no release has that file, the action compiles the program and keeps it in
the cache. An action is thus correct at each commit, and fast at a commit with
a release.

## Make a release

1. Set `version` in `Cargo.toml`.
2. Run `cargo update --workspace`, which writes the version into `Cargo.lock`.
3. Merge the change into `main`.
4. Put the tag on that commit of `main`, and push the tag:

   ```bash
   git tag --annotate vX.Y.Z --message vX.Y.Z <commit>
   git push origin vX.Y.Z
   ```

5. Wait until the workflow `Release` ends. It stops when the tag is not the
   version in `Cargo.toml`. It makes the release with a list of the merged pull
   requests, builds the three programs and uploads them.
6. Make sure that the release has three files, and that each name has the
   digest that `actions/plan/digest.sh` prints on the tagged commit:

   ```text
   cargo-dissect-<digest>-Linux-x86_64.tar.gz
   cargo-dissect-<digest>-Linux-aarch64.tar.gz
   cargo-dissect-<digest>-Darwin-arm64.tar.gz
   ```

7. Move the tag `v0` to the same commit:

   ```bash
   git tag --force v0 "vX.Y.Z^{commit}"
   git push --force origin v0
   ```

8. Start a workflow that uses the actions at `@v0`. The step that installs the
   program must print `The program comes from the release X.Y.Z`.

The README and [`ci.md`](ci.md) show the workflow and the actions at `@v0`, so
step 7 gives the new version to each project that uses them. Do step 7 after
step 6. Before the files exist, an action at that commit compiles the program.

A manual run of the workflow `Release` builds and starts the three programs,
and it makes no release.

## After a release

A commit on `main` that changes `Cargo.toml`, `Cargo.lock` or `src` has
another digest, so it has no program in a release. `v0` stays on the tagged
commit until the next release.
