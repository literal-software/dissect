# Source

The code of `billing`.

- [`lib.rs`](lib.rs): what other crates use
- [`invoice.rs`](invoice.rs): an invoice and its totals
- [`tax.rs`](tax.rs): tax rates
- [`discount.rs`](discount.rs): discounts
- [`terms.rs`](terms.rs): payment terms and due dates
- [`import.rs`](import.rs): reads a price list from CSV
- [`export.rs`](export.rs): writes an invoice as JSON and CSV
- [`template.rs`](template.rs): writes an invoice as a letter
