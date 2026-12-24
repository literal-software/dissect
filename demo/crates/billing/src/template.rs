use crate::{Invoice, terms};

const TEMPLATE: &str = include_str!("../templates/invoice.txt");

/// The invoice as a letter.
pub fn letter(invoice: &Invoice) -> String {
  fill(TEMPLATE, invoice)
}

/// Replaces each name in braces.
pub fn fill(template: &str, invoice: &Invoice) -> String {
  template
    .replace("{number}", &format!("{:05}", invoice.number))
    .replace("{customer}", &invoice.customer)
    .replace("{issued}", &invoice.issued.to_string())
    .replace("{due}", &terms::due(invoice.issued).to_string())
    .replace("{total}", &invoice.total().to_string())
}
