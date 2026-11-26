use async_trait::async_trait;
use loco_rs::{app::AppContext, model::ModelError, Result};
use zerpto_core::events::{consumer::EventHandler, envelope::EventEnvelope};

use super::payment_event::PaymentEvent;
use crate::models::{
    ap_invoices, ar_invoices, customer_prepayments, payment_allocations::DocumentKind,
};

/// Applies payment's events to the invoices and bills:
/// `customer_payment.posted` and `vendor_payment.posted`, `.allocated`,
/// `.allocation_removed` and `.voided`. They move `amount_due` and the status.
///
/// Idempotent and safe out of order: see `models::payment_allocations`. A
/// failed query has the event redelivered; applying the parts that had
/// succeeded again changes nothing.
pub struct PaymentEventHandler;

#[async_trait]
impl EventHandler for PaymentEventHandler {
    async fn handle(&self, ctx: &AppContext, event: EventEnvelope) -> Result<()> {
        let Some(payment) = PaymentEvent::read(&event) else {
            return Ok(());
        };
        if let Some((tenant_id, payment_id, customer_id, amount)) = payment.prepayment {
            customer_prepayments::Model::record(
                &ctx.db,
                tenant_id,
                payment_id,
                customer_id,
                amount,
            )
            .await
            .map_err(ModelError::from)?;
        }
        for change in &payment.changes {
            match payment.kind {
                DocumentKind::ArInvoice => {
                    ar_invoices::Model::apply_payment(&ctx.db, change).await?;
                }
                DocumentKind::ApInvoice => {
                    ap_invoices::Model::apply_payment(&ctx.db, change).await?;
                }
            }
        }
        tracing::info!(event_id = %event.id, event_type = %event.event_type, "payment event applied");
        Ok(())
    }
}
