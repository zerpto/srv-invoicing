use loco_rs::prelude::*;

use super::{InvoiceError, Model};
use crate::{events, models::Status};

impl Model {
    /// Marks a frozen draft posted with the entry accounting booked for it, and records
    /// `ar_invoice.posted` in the same transaction.
    ///
    /// An invoice already posted with that entry is returned as it is, and nothing is published
    /// again.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` when the invoice is no longer the frozen draft; the
    /// outer error is a failed query.
    pub(super) async fn finish_posting(
        &self,
        db: &DatabaseConnection,
        journal_entry_id: Uuid,
    ) -> ModelResult<Result<Self, InvoiceError>> {
        let txn = db.begin().await?;
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        if current.status != Status::Draft.as_str() {
            txn.commit().await?;
            return Ok(if current.journal_entry_id == Some(journal_entry_id) {
                Ok(current)
            } else {
                Err(InvoiceError::NotPostable)
            });
        }
        let total = current.total;
        let mut invoice = current.into_active_model();
        invoice.status = ActiveValue::set(Status::Posted.as_str().to_string());
        invoice.journal_entry_id = ActiveValue::set(Some(journal_entry_id));
        invoice.amount_due = ActiveValue::set(total);
        invoice.posting_started_at = ActiveValue::set(None);
        let invoice = invoice.update(&txn).await?;
        let lines = invoice.lines(&txn).await?;
        events::ar_invoice_posted(&txn, &invoice, &lines).await?;
        txn.commit().await?;
        Ok(Ok(invoice))
    }
}
