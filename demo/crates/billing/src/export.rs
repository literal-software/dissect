use std::fmt::Write;

use serde_json::{Value, json};

use crate::Invoice;

/// The invoice with its totals as JSON.
pub fn to_json(invoice: &Invoice) -> Value {
  json!({
    "invoice": invoice,
    "tax": invoice.tax(),
    "total": invoice.total(),
  })
}

/// One row for each line of the invoice.
pub fn to_csv(invoice: &Invoice) -> String {
  let mut text = "label,quantity,price,total\n".to_owned();

  for line in &invoice.lines {
    let label = quoted(&line.label);
    let (price, total) = (line.price, line.total());
    let _ = writeln!(text, "{label},{},{price},{total}", line.quantity);
  }

  text
}

/// Quotes a field that a comma or a quote would break.
pub fn quoted(field: &str) -> String {
  if field.contains([',', '"', '\n']) {
    format!("\"{}\"", field.replace('"', "\"\""))
  } else {
    field.to_owned()
  }
}
