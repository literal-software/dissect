#!/usr/bin/env bash
# Finds the shards that did not pass on these files yet.
#
# `actions/passed` leaves an artifact for each shard that passed. The name of
# the artifact has a hash of all files in the commit, so any other content
# needs a new run. Without an answer from GitHub, every shard runs.
set -euo pipefail

usage="usage: check.sh <number of shards> <patterns to ignore>"
shards=${1:?$usage}
ignore=${2?$usage}

# The path and the content of each file, with the version of dissect.
state_key() {
  local paths=(.) pattern

  while read -r pattern; do
    if [ -n "$pattern" ]; then
      paths+=(":(exclude,glob)$pattern")
    fi
  done <<< "$ignore"

  {
    "$(dirname "$0")/../plan/digest.sh"
    git ls-files --stage -- "${paths[@]}"
  } | git hash-object --stdin
}

# A fork can write artifacts too, so only those of this repository count.
has_passed() {
  local found
  found=$(gh api "repos/$GITHUB_REPOSITORY/actions/artifacts?name=$1" --jq '
    [.artifacts[]
      | select(.expired | not)
      | select(.workflow_run | .head_repository_id == .repository_id)
    ] | length
  ') && [ "$found" -gt 0 ]
}

key=$(state_key)
missing=()

for number in $(seq "$shards"); do
  # Other events run every shard. The main branch then takes over the records
  # of the pull request, and a nightly run tests everything.
  if [ "$GITHUB_EVENT_NAME" != pull_request ] ||
    ! has_passed "dissect-passed-$key-$number-of-$shards"; then
    missing+=("\"$number/$shards\"")
  fi
done

echo "key=$key"
(IFS=, && echo "shards=[${missing[*]-}]")
