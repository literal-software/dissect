#!/usr/bin/env bash
# Prints the number of shards for the workspace in the current folder.
#
# It is known before anything is compiled, so the number of tests is the number
# of attributes such as `#[test]` in the source. The inputs are the variables
# SHARDS, TESTS_PER_SHARD and MAX_SHARDS. See action.yml.
set -euo pipefail

test_attribute='^[[:space:]]*#\[([a-z_0-9]+::)*(test|rstest|test_case)[](]'

count_tests() {
  { git grep -hE "$test_attribute" -- '*.rs' || true; } | wc -l
}

# The programs that `--shard` can divide. The runner has the stable toolchain,
# so no other one is installed for this.
count_programs() {
  RUSTUP_TOOLCHAIN=stable \
    cargo metadata --no-deps --offline --format-version 1 |
    jq '[
      .packages[].targets[]
      | select(.test and .kind != ["custom-build"])
      | if .kind[0] | IN("test", "bin", "example", "bench")
        then .kind[0] + " " + .name
        else "lib" end
    ] | unique | length'
}

if [ -n "$SHARDS" ]; then
  echo "$SHARDS"
  exit
fi

tests=$(count_tests)
shards=$(((tests + TESTS_PER_SHARD - 1) / TESTS_PER_SHARD))
programs=$(count_programs) || programs=1

for limit in "$MAX_SHARDS" "$programs"; do
  if [ "$shards" -gt "$limit" ]; then
    shards=$limit
  fi
done

echo "$((shards > 0 ? shards : 1))"
