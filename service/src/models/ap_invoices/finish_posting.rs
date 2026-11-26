use loco_rs::prelude::*;

use super::{BillError, Model};
use crate::models::{
    payment_allocations::{self, DocumentKind},
    Status,
};

impl Model {
    /// Marks a frozen draft posted with the entry accounting booked for it and
    /// the down payments payment applied to it, which come off the amount
    /// due (the monolith's `settle_status`), with what payment's events have
    /// already said about its allocations (a down payment taken back before
    /// the posting finished). A bill already posted with that entry is
    /// returned as it is.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` when the bill is no longer the frozen draft; the outer
    /// error is a failed query.
    pub(super) async fn finish_posting(
        &self,
        db: &DatabaseConnection,
        journal_entry_id: Uuid,
        applied: Decimal,
    ) -> ModelResult<Result<Self, BillError>> {
        let txn = db.begin().await?;
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        if current.status != Status::Draft.as_str() {
            txn.commit().await?;
            return Ok(if current.journal_entry_id == Some(journal_entry_id) {
                Ok(current)
            } else {
                Err(BillError::NotDraft)
            });
        }
        let total = current.total;
        let paid = applied
            + payment_allocations::Model::adjustment(
                &txn,
                self.tenant_id,
                DocumentKind::ApInvoice,
                self.id,
            )
            .await?;
        let amount_due = payment_allocations::amount_due(total, paid);
        let status = if paid > Decimal::ZERO {
            Status::settled(amount_due, total)
        } else {
            Status::Posted
        };
        let mut bill = current.into_active_model();
        bill.status = ActiveValue::set(status.as_str().to_string());
        bill.journal_entry_id = ActiveValue::set(Some(journal_entry_id));
        bill.amount_due = ActiveValue::set(amount_due);
        bill.down_payment_applied = ActiveValue::set(applied);
        bill.posting_started_at = ActiveValue::set(None);
        let bill = bill.update(&txn).await?;
        txn.commit().await?;
        Ok(Ok(bill))
    }
}
