#!/usr/bin/env bash
# Finds the shards that did not pass on these files yet.
#
# `actions/passed` leaves an artifact for each shard that passed. The name of
# the artifact has a hash of all files in the commit, so any other content
# needs a new run. Without an answer from GitHub, every shard runs.
#
# The inputs are the variables SKIP_TESTED, SHARDS, NAME and IGNORE. See
# action.yml.
set -euo pipefail

# The path and the content of each file, with the version of dissect.
state_key() {
  local paths=(.) pattern

  while read -r pattern; do
    if [ -n "$pattern" ]; then
      paths+=(":(exclude,glob)$pattern")
    fi
  done <<< "$IGNORE"

  {
    echo "$NAME"
    "$(dirname "$0")/../plan/digest.sh"
    git ls-files --stage -- "${paths[@]}"
  } | git hash-object --stdin
}

# A merge has the files of its pull request when the main branch did not move.
# A manual or a nightly run starts every shard.
may_skip() {
  [ "$SKIP_TESTED" = true ] &&
    [[ $GITHUB_EVENT_NAME == pull_request || $GITHUB_EVENT_NAME == push ]]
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

for number in $(seq "$SHARDS"); do
  if ! may_skip || ! has_passed "dissect-passed-$key-$number-of-$SHARDS"; then
    missing+=("\"$number/$SHARDS\"")
  fi
done

echo "key=$key"
(IFS=, && echo "shards=[${missing[*]-}]")
