# Index

Joins the crates of a build and finds a function by its name or hash.

- [`mod.rs`](mod.rs): the index
- [`items.rs`](items.rs): the graph of all items, and what each of them reaches
- [`joined.rs`](joined.rs): joins the items of the crates and finds what each
  of them refers to
- [`outside.rs`](outside.rs): the dependencies as items of the graph
- [`components.rs`](components.rs): groups of items that refer to each other
- [`visits.rs`](visits.rs): the marks of a search of the graph
- [`tests/`](tests/): the unit tests, by the name of the tested file
