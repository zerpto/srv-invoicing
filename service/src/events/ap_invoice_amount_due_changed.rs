use std::collections::BTreeSet;

use sea_orm::{ConnectionTrait, DbErr};
use serde_json::{json, Map, Value};
use zerpto_core::{
    events::{envelope::EventEnvelope, outbox},
    helpers::format_amount,
};

use super::amount_due_fields::amount_due_fields;
use crate::models::{ap_invoice_lines, ap_invoices, payment_allocations::DueChange};

/// Records `ap_invoice.amount_due_changed` (stream `INVOICING`) in the outbox.
/// Pass the **same transaction** that changes the amount due, and the bill as
/// it is after the change.
///
/// # Errors
///
/// When the outbox row cannot be written.
pub async fn ap_invoice_amount_due_changed<C: ConnectionTrait>(
    db: &C,
    bill: &ap_invoices::Model,
    lines: &[ap_invoice_lines::Model],
    change: &DueChange,
) -> Result<(), DbErr> {
    let purchase_order_ids: BTreeSet<String> = lines
        .iter()
        .filter_map(|line| line.purchase_order_id)
        .map(|id| id.hyphenated().to_string())
        .collect();
    let mut data = Map::new();
    for (key, value) in [
        ("tenant_id", json!(bill.tenant_id)),
        ("invoice_id", json!(bill.id)),
        ("number", json!(bill.number)),
        ("vendor_id", json!(bill.vendor_id)),
        ("due_date", json!(bill.due_date.to_string())),
        ("currency", json!(bill.currency)),
        ("total", json!(format_amount(&bill.total))),
        ("amount_due", json!(format_amount(&bill.amount_due))),
        ("status", json!(bill.status)),
        ("purchase_order_ids", json!(purchase_order_ids)),
    ] {
        data.insert(key.to_string(), value);
    }
    amount_due_fields(&mut data, change);
    let envelope = EventEnvelope::new(
        "ap_invoice.amount_due_changed",
        Some(bill.tenant_id.hyphenated().to_string()),
        Value::Object(data),
    );
    outbox::Model::enqueue(
        db,
        "zerpto.invoicing.ap_invoice.amount_due_changed",
        &envelope,
    )
    .await?;
    Ok(())
}
