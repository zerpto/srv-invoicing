use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::helpers::format_amount;

use crate::{http::IdKind, models::ap_invoice_lines};

/// A line of a vendor bill (`bll-`) (`InvoiceLine` in the API contract).
/// Customer invoice lines are [`super::ArInvoiceLine`].
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct InvoiceLine {
    pub id: String,
    pub item_id: Option<String>,
    /// Bills only: the goods receipt line billed.
    pub receipt_line_id: Option<String>,
    pub description: String,
    pub quantity: String,
    pub unit_price: String,
    /// There are no tax rates yet: always null.
    pub tax_rate_id: Option<String>,
    pub account_id: String,
    pub line_subtotal: String,
    pub line_tax: String,
    pub line_total: String,
}

impl From<ap_invoice_lines::Model> for InvoiceLine {
    fn from(line: ap_invoice_lines::Model) -> Self {
        Self {
            id: IdKind::ApInvoiceLine.ids().encode(&line.id),
            item_id: line.item_id.map(|id| IdKind::Item.ids().encode(&id)),
            receipt_line_id: line
                .receipt_line_id
                .map(|id| IdKind::GoodsReceiptLine.ids().encode(&id)),
            description: line.description,
            quantity: format_amount(&line.quantity),
            unit_price: format_amount(&line.unit_price),
            tax_rate_id: None,
            account_id: IdKind::Account.ids().encode(&line.account_id),
            line_subtotal: format_amount(&line.line_subtotal),
            line_tax: format_amount(&line.line_tax),
            line_total: format_amount(&line.line_total),
        }
    }
}
