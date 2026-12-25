# Check

Finds the shards that already passed on the same files. It needs no compiler.

- [`action.yml`](action.yml): the inputs and the outputs
- [`count.sh`](count.sh): chooses the number of shards
- [`check.sh`](check.sh): makes the hash of the files and asks GitHub for it
