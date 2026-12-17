use serde_json::{json, Value};
use uuid::Uuid;
use zerpto_core::helpers::format_amount;

use crate::models::{ar_invoice_lines, ar_invoices};

/// What `ar_invoice.posted` and `ar_invoice.voided` both say about the invoice and its lines
/// (`contract.event`, `events/invoicing/`).
///
/// Ids are plain lowercase UUIDs, amounts and quantities decimal strings with two decimals; a
/// line's `amount` is its subtotal before tax.
pub(super) fn ar_invoice_data(
    invoice: &ar_invoices::Model,
    lines: &[ar_invoice_lines::Model],
) -> Value {
    let id = |id: Uuid| id.hyphenated().to_string();
    let mut sales_order_ids: Vec<Uuid> = Vec::new();
    for order in lines.iter().filter_map(|line| line.sales_order_id) {
        if !sales_order_ids.contains(&order) {
            sales_order_ids.push(order);
        }
    }
    json!({
        "tenant_id": id(invoice.tenant_id),
        "invoice_id": id(invoice.id),
        "number": invoice.number,
        "customer_id": id(invoice.customer_id),
        "invoice_date": invoice.invoice_date.to_string(),
        "due_date": invoice.due_date.to_string(),
        "currency": invoice.currency,
        "total": format_amount(&invoice.total),
        // Null only for an invoice with nothing to book (a total of zero),
        // which is posted without an entry.
        "journal_entry_id": invoice.journal_entry_id.map(id),
        "sales_order_ids": sales_order_ids.into_iter().map(id).collect::<Vec<_>>(),
        "lines": lines.iter().map(|line| json!({
            "line_id": id(line.id),
            "item_id": line.item_id.map(id),
            "quantity": format_amount(&line.quantity),
            "amount": format_amount(&line.line_subtotal),
            "sales_order_id": line.sales_order_id.map(id),
            "sales_order_line_id": line.sales_order_line_id.map(id),
            "delivery_id": line.delivery_id.map(id),
            "delivery_line_id": line.delivery_line_id.map(id),
        })).collect::<Vec<_>>(),
    })
}
