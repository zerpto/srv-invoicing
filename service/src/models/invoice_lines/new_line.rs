use sea_orm::prelude::Decimal;

/// A line of an invoice or bill as the client sends it, already checked for
/// shape.
#[derive(Debug, Clone)]
pub struct NewLine {
    /// API ids.
    pub item_id: Option<String>,
    /// Bills only: the goods receipt line billed. Ignored on invoices.
    pub receipt_line_id: Option<String>,
    pub tax_rate_id: Option<String>,
    pub account_id: Option<String>,
    pub description: String,
    pub quantity: Decimal,
    pub unit_price: Decimal,
}
