# Index

Joins the crates of a build and finds a function by its name or hash.

- [`mod.rs`](mod.rs): the index
- [`items.rs`](items.rs): the graph of all items, and what each of them reaches
- [`components.rs`](components.rs): groups of items that refer to each other
- [`tests/`](tests/): the unit tests, by the name of the tested file
