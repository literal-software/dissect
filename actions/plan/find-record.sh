#!/usr/bin/env bash
# Gets the record of the pull request that a commit of the main branch comes
# from. GitHub does not share the cache of a pull request with other branches,
# so a merge would repeat the tests that its pull request already ran.
#
# Without such a record, the record from the cache stays.
set -euo pipefail

usage="usage: find-record.sh <repository> <commit> <artifact> <folder>"
repository=${1:?$usage}
commit=${2:?$usage}
artifact=${3:?$usage}
folder=${4:?$usage}

# The head commit of the pull request. A fork can change its own record, so
# it does not count.
find_head() {
  gh api "repos/$repository/commits/$commit/pulls" --jq "
    [.[] | select(.head.repo.full_name == \"$repository\")][0].head.sha // empty
  "
}

# The run of the newest record with this name.
find_run() {
  gh api "repos/$repository/actions/artifacts?name=$artifact-$1" --jq '
    [.artifacts[] | select(.expired | not)]
    | max_by(.created_at).workflow_run.id // empty
  '
}

skip() {
  echo "$1. The record comes from the cache"
  exit 0
}

head=$(find_head) || skip "The job has no permission to read pull requests"
[ -n "$head" ] || skip "The commit belongs to no pull request"

run=$(find_run "$head") || skip "The job has no permission to read artifacts"
[ -n "$run" ] || skip "The pull request has no record"

new=$(mktemp -d)
gh run download "$run" --repo "$repository" --name "$artifact-$head" \
  --dir "$new" ||
  skip "The record cannot be downloaded"

mv -f "$new/dissect-record" "$folder/dissect-record"
echo "The record comes from the pull request with the commit $head"
