#!/usr/bin/env bash
# Deletes the saved files of this branch that a newer one replaces.
#
# GitHub cannot write into the artifact or the cache of an earlier run. So each
# run saves new ones, and only the newest is useful. The job needs the
# permission `actions: write`. Without it, the files stay until they expire.
#
# The inputs are the variables RECORDS and DEPENDENCIES, the starts of the
# names, and BRANCH.
set -euo pipefail

repository=repos/$GITHUB_REPOSITORY

# The caches of this branch with this start of the name, the newest one first.
find_caches() {
  gh api "$repository/actions/caches?key=$1&ref=$GITHUB_REF&per_page=100" \
    --jq '.actions_caches | sort_by(.created_at) | reverse | .[].id'
}

# The records that earlier runs of this branch kept as an artifact. One of a
# fork can have the same branch name, so the repository must be the same.
find_artifacts() {
  gh api "$repository/actions/artifacts?per_page=100" --jq "
    [.artifacts[]
      | select(.expired | not)
      | select(.name | startswith(\"$RECORDS\"))
      | select(.workflow_run | .head_branch == \"$BRANCH\"
          and .head_repository_id == .repository_id)
    ] | sort_by(.created_at) | reverse | .[].id"
}

# Deletes each file after the first one.
delete_replaced() {
  local kind=$1 id

  while read -r id; do
    if ! gh api --silent --method DELETE "$repository/actions/$kind/$id"; then
      echo "The job cannot delete files. They stay until they expire"
      exit 0
    fi

    echo "Deleted a replaced file ($kind)"
  done < <(tail -n +2)
}

find_caches "$RECORDS" | delete_replaced caches
find_caches "$DEPENDENCIES" | delete_replaced caches

if [ "$GITHUB_EVENT_NAME" = pull_request ]; then
  find_artifacts | delete_replaced artifacts
fi
