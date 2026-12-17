use sea_orm::{ConnectionTrait, DbErr};
use zerpto_core::events::{envelope::EventEnvelope, outbox};

use super::ar_invoice_data::ar_invoice_data;
use crate::models::{ar_invoice_lines, ar_invoices};

/// Records `ar_invoice.posted` (subject `zerpto.invoicing.ar_invoice.posted`, stream `INVOICING`)
/// in the outbox.
///
/// Pass the **same transaction** that moves the invoice from draft to posted, and its lines in
/// position order.
///
/// # Errors
///
/// When the outbox row cannot be written.
pub async fn ar_invoice_posted<C: ConnectionTrait>(
    db: &C,
    invoice: &ar_invoices::Model,
    lines: &[ar_invoice_lines::Model],
) -> Result<(), DbErr> {
    let envelope = EventEnvelope::new(
        "ar_invoice.posted",
        Some(invoice.tenant_id.hyphenated().to_string()),
        ar_invoice_data(invoice, lines),
    );
    outbox::Model::enqueue(db, "zerpto.invoicing.ar_invoice.posted", &envelope).await?;
    Ok(())
}
