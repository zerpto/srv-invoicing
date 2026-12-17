use chrono::NaiveDate;
use sea_orm::{ConnectionTrait, DbErr};
use serde_json::Value;
use zerpto_core::events::{envelope::EventEnvelope, outbox};

use super::ar_invoice_data::ar_invoice_data;
use crate::models::{ar_invoice_lines, ar_invoices};

/// Records `ar_invoice.voided` (subject `zerpto.invoicing.ar_invoice.voided`, stream `INVOICING`)
/// in the outbox.
///
/// Pass the **same transaction** that moves the invoice from posted to void, its lines in position
/// order (as posted), and `voided_on`, the tenant's date the reversal is booked on.
///
/// # Errors
///
/// When the outbox row cannot be written.
pub async fn ar_invoice_voided<C: ConnectionTrait>(
    db: &C,
    invoice: &ar_invoices::Model,
    lines: &[ar_invoice_lines::Model],
    voided_on: NaiveDate,
) -> Result<(), DbErr> {
    let mut data = ar_invoice_data(invoice, lines);
    if let Value::Object(fields) = &mut data {
        fields.insert(
            "voided_on".to_string(),
            Value::String(voided_on.to_string()),
        );
    }
    let envelope = EventEnvelope::new(
        "ar_invoice.voided",
        Some(invoice.tenant_id.hyphenated().to_string()),
        data,
    );
    outbox::Model::enqueue(db, "zerpto.invoicing.ar_invoice.voided", &envelope).await?;
    Ok(())
}
