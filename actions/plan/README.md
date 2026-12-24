# Plan

Restores the record, builds the tests, selects them and uploads the plan. It can
also run a small plan itself.

- [`action.yml`](action.yml): the inputs and the steps
- [`find-record.sh`](find-record.sh): gets the record of a merged pull request
- [`install.sh`](install.sh): downloads this program from a release, or compiles
  it
- [`digest.sh`](digest.sh): the digest of the source, which names the files of a
  release
