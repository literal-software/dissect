#!/usr/bin/env bash
# Installs cargo-dissect. It downloads the program from the release that was
# built from this source. Without such a release, it compiles the source.
set -euo pipefail

usage="usage: install.sh <folder>"
root=${1:?$usage}
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
source=$(cd "$here/../.." && pwd)
releases=https://github.com/literal-software/dissect/releases/download

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$source/Cargo.toml" | head -1)
file=cargo-dissect-$("$here/digest.sh")-$(uname -s)-$(uname -m).tar.gz
address=${DISSECT_RELEASES:-$releases}/v$version/$file

download() {
  local archive
  archive=$(mktemp)
  curl --fail --silent --location --retry 2 --max-time 60 \
    --output "$archive" "$address" &&
    tar -xzf "$archive" -C "$root/bin" &&
    "$root/bin/cargo-dissect" dissect --version
}

mkdir -p "$root/bin"

if download; then
  echo "The program comes from the release $version"
  exit 0
fi

echo "No release has this source. Cargo compiles it"
cargo install --locked --force --path "$source" --root "$root"
