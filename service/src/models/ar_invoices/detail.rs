use super::Model;
use crate::models::ar_invoice_lines;

/// An invoice with its lines, in order.
#[derive(Debug)]
pub struct Detail {
    pub invoice: Model,
    pub lines: Vec<ar_invoice_lines::Model>,
}
