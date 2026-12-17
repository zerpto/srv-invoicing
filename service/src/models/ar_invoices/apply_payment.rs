use loco_rs::prelude::*;

use super::{Column, Entity, Model};
use crate::{
    events,
    models::{
        payment_allocations::{self, DocumentChange, DocumentKind},
        Status,
    },
};

impl Model {
    /// Applies what a payment event says about one invoice: records its allocations, works out what
    /// the invoice owes from all of them and moves the status (`posted`, `partially_paid`, `paid`),
    /// publishing `ar_invoice.amount_due_changed` in the same transaction when the amount moved.
    ///
    /// Safe to repeat and to receive out of order.
    ///
    /// Ported from the monolith's `take_payment` and `settle_status`. Money
    /// for an invoice that is unknown here, of another customer or in another
    /// currency is logged and ignored: redelivery cannot fix it.
    ///
    /// # Errors
    ///
    /// When a query fails.
    // `party_id` is the payment's customer; it is compared with the document's customer on purpose, not
    // with the currency next to it.
    #[allow(clippy::suspicious_operation_groupings)]
    pub async fn apply_payment(
        db: &DatabaseConnection,
        change: &DocumentChange,
    ) -> ModelResult<()> {
        let txn = db.begin().await?;
        let found = Entity::find()
            .filter(Column::TenantId.eq(change.tenant_id))
            .filter(Column::Id.eq(change.document_id))
            .lock_exclusive()
            .one(&txn)
            .await?;
        let Some(current) = found else {
            tracing::error!(invoice_id = %change.document_id, payment_id = %change.payment_id, "payment for an unknown invoice; ignored");
            return Ok(());
        };
        if current.customer_id != change.party_id || current.currency != change.currency {
            tracing::error!(invoice_id = %current.id, payment_id = %change.payment_id, "payment of another customer or currency; ignored");
            return Ok(());
        }
        payment_allocations::Model::note(&txn, DocumentKind::ArInvoice, change).await?;
        if !matches!(
            Status::parse(&current.status),
            Some(Status::Posted | Status::PartiallyPaid | Status::Paid)
        ) {
            tracing::error!(invoice_id = %current.id, payment_id = %change.payment_id, status = %current.status, "payment for an invoice that takes no money; status kept");
            txn.commit().await?;
            return Ok(());
        }
        let paid = payment_allocations::Model::adjustment(
            &txn,
            current.tenant_id,
            DocumentKind::ArInvoice,
            current.id,
        )
        .await?;
        let amount_due = payment_allocations::amount_due(current.total, paid);
        if let Some(moved) = change.due_change(current.amount_due, amount_due) {
            let status = Status::settled(amount_due, current.total);
            let mut invoice = current.into_active_model();
            invoice.amount_due = ActiveValue::set(amount_due);
            invoice.status = ActiveValue::set(status.as_str().to_string());
            let invoice = invoice.update(&txn).await?;
            let lines = invoice.lines(&txn).await?;
            events::ar_invoice_amount_due_changed(&txn, &invoice, &lines, &moved).await?;
        }
        txn.commit().await?;
        Ok(())
    }
}
