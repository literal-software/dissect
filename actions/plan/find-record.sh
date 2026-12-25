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

# The number of the pull request. A fork can change its own record, so it does
# not count.
find_pull_request() {
  gh api "repos/$repository/commits/$commit/pulls" --jq "
    [.[] | select(.head.repo.full_name == \"$repository\")][0].number // empty
  "
}

# The last commits of the pull request, the newest one first. The tests did
# not start for a commit whose files had passed before, so it has no record.
find_commits() {
  gh api --paginate "repos/$repository/pulls/$1/commits?per_page=100" \
    --jq '.[].sha' | tail -10 | sed '1!G;h;$!d'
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

number=$(find_pull_request) ||
  skip "The job has no permission to read pull requests"
[ -n "$number" ] || skip "The commit belongs to no pull request"

commits=$(find_commits "$number") ||
  skip "The job has no permission to read pull requests"
run=

for head in $commits; do
  run=$(find_run "$head") || skip "The job has no permission to read artifacts"
  [ -z "$run" ] || break
done

[ -n "$run" ] || skip "The pull request has no record"

new=$(mktemp -d)
gh run download "$run" --repo "$repository" --name "$artifact-$head" \
  --dir "$new" ||
  skip "The record cannot be downloaded"

mv -f "$new/dissect-record" "$folder/dissect-record"
echo "The record comes from the pull request with the commit $head"
