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
    /// Applies what a payment event says about one bill: records its allocations, works out what
    /// the bill owes from its `down_payment_applied` and all of them, and moves the status
    /// (`posted`, `partially_paid`, `paid`), publishing `ap_invoice.amount_due_changed` in the same
    /// transaction when the amount moved.
    ///
    /// Safe to repeat and to receive out of order.
    ///
    /// Ported from the monolith's `take_payment`, `restore_payment` and
    /// `settle_status`. A bill still being posted only records the
    /// allocations; posting counts them. Money for a bill that is unknown
    /// here, of another vendor or in another currency is logged and ignored:
    /// redelivery cannot fix it.
    ///
    /// # Errors
    ///
    /// When a query fails.
    // `party_id` is the payment's vendor; it is compared with the document's vendor on purpose, not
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
            tracing::error!(bill_id = %change.document_id, payment_id = %change.payment_id, "payment for an unknown bill; ignored");
            return Ok(());
        };
        if current.vendor_id != change.party_id || current.currency != change.currency {
            tracing::error!(bill_id = %current.id, payment_id = %change.payment_id, "payment of another vendor or currency; ignored");
            return Ok(());
        }
        payment_allocations::Model::note(&txn, DocumentKind::ApInvoice, change).await?;
        match Status::parse(&current.status) {
            Some(Status::Posted | Status::PartiallyPaid | Status::Paid) => {}
            Some(Status::Draft) => {
                txn.commit().await?;
                return Ok(());
            }
            _ => {
                tracing::warn!(bill_id = %current.id, payment_id = %change.payment_id, status = %current.status, "payment for a bill that takes no money; status kept");
                txn.commit().await?;
                return Ok(());
            }
        }
        let paid = current.down_payment_applied
            + payment_allocations::Model::adjustment(
                &txn,
                current.tenant_id,
                DocumentKind::ApInvoice,
                current.id,
            )
            .await?;
        let amount_due = payment_allocations::amount_due(current.total, paid);
        if let Some(moved) = change.due_change(current.amount_due, amount_due) {
            let status = Status::settled(amount_due, current.total);
            let mut bill = current.into_active_model();
            bill.amount_due = ActiveValue::set(amount_due);
            bill.status = ActiveValue::set(status.as_str().to_string());
            let bill = bill.update(&txn).await?;
            let lines = bill.lines(&txn).await?;
            events::ap_invoice_amount_due_changed(&txn, &bill, &lines, &moved).await?;
        }
        txn.commit().await?;
        Ok(())
    }
}
