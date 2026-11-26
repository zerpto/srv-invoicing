use std::collections::BTreeSet;

use sea_orm::{ConnectionTrait, DbErr};
use serde_json::{json, Map, Value};
use zerpto_core::{
    events::{envelope::EventEnvelope, outbox},
    helpers::format_amount,
};

use super::amount_due_fields::amount_due_fields;
use crate::models::{ar_invoice_lines, ar_invoices, payment_allocations::DueChange};

/// Records `ar_invoice.amount_due_changed` (stream `INVOICING`) in the outbox.
/// Pass the **same transaction** that changes the amount due, and the invoice
/// as it is after the change.
///
/// # Errors
///
/// When the outbox row cannot be written.
pub async fn ar_invoice_amount_due_changed<C: ConnectionTrait>(
    db: &C,
    invoice: &ar_invoices::Model,
    lines: &[ar_invoice_lines::Model],
    change: &DueChange,
) -> Result<(), DbErr> {
    let sales_order_ids: BTreeSet<String> = lines
        .iter()
        .filter_map(|line| line.sales_order_id)
        .map(|id| id.hyphenated().to_string())
        .collect();
    let mut data = Map::new();
    for (key, value) in [
        ("tenant_id", json!(invoice.tenant_id)),
        ("invoice_id", json!(invoice.id)),
        ("number", json!(invoice.number)),
        ("customer_id", json!(invoice.customer_id)),
        ("due_date", json!(invoice.due_date.to_string())),
        ("currency", json!(invoice.currency)),
        ("total", json!(format_amount(&invoice.total))),
        ("amount_due", json!(format_amount(&invoice.amount_due))),
        ("status", json!(invoice.status)),
        ("sales_order_ids", json!(sales_order_ids)),
    ] {
        data.insert(key.to_string(), value);
    }
    amount_due_fields(&mut data, change);
    let envelope = EventEnvelope::new(
        "ar_invoice.amount_due_changed",
        Some(invoice.tenant_id.hyphenated().to_string()),
        Value::Object(data),
    );
    outbox::Model::enqueue(
        db,
        "zerpto.invoicing.ar_invoice.amount_due_changed",
        &envelope,
    )
    .await?;
    Ok(())
}
