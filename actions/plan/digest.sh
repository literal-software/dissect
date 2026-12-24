#!/usr/bin/env bash
# Prints a digest of the source of cargo-dissect. The cache and the files of a
# release have it in their names, so an action never uses another version.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."

find Cargo.toml Cargo.lock src -type f | LC_ALL=C sort |
  git hash-object --stdin-paths | git hash-object --stdin
