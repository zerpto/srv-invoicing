use loco_rs::prelude::*;

use super::{InvoiceError, Model};
use crate::{
    events,
    models::{ar_invoice_lines, Freeze, Status},
};

impl Model {
    /// Starts posting a draft, under its row lock. An invoice with nothing to
    /// book (a total of zero) is posted at once without an entry, as in the
    /// monolith, and `ar_invoice.posted` is recorded in the same
    /// transaction. Otherwise the draft is frozen with `receivable` as the
    /// account it books to; a draft frozen before keeps its account, so a
    /// retry books exactly what the first attempt did.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why it was refused; the outer error is a failed
    /// query.
    pub(super) async fn freeze(
        &self,
        db: &DatabaseConnection,
        receivable: Option<Uuid>,
    ) -> ModelResult<Result<Freeze<Self>, InvoiceError>> {
        let txn = db.begin().await?;
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        if current.status != Status::Draft.as_str() {
            return Ok(Err(InvoiceError::NotPostable));
        }
        let lines = ar_invoice_lines::Entity::find()
            .filter(ar_invoice_lines::Column::TenantId.eq(self.tenant_id))
            .filter(ar_invoice_lines::Column::ArInvoiceId.eq(self.id))
            .count(&txn)
            .await?;
        if lines == 0 {
            return Ok(Err(InvoiceError::NoLines));
        }
        if current.total <= Decimal::ZERO {
            let total = current.total;
            let mut invoice = current.into_active_model();
            invoice.status = ActiveValue::set(Status::Posted.as_str().to_string());
            invoice.amount_due = ActiveValue::set(total);
            invoice.posting_started_at = ActiveValue::set(None);
            let invoice = invoice.update(&txn).await?;
            let lines = invoice.lines(&txn).await?;
            events::ar_invoice_posted(&txn, &invoice, &lines).await?;
            txn.commit().await?;
            return Ok(Ok(Freeze::Booked(invoice)));
        }
        if current.posting_started_at.is_some() && current.receivable_account_id.is_some() {
            txn.commit().await?;
            return Ok(Ok(Freeze::Frozen(current)));
        }
        // The total was zero when the account was (not) looked up.
        let Some(account) = receivable else {
            return Ok(Err(InvoiceError::Changed));
        };
        let mut invoice = current.into_active_model();
        invoice.posting_started_at = ActiveValue::set(Some(chrono::Utc::now().into()));
        invoice.receivable_account_id = ActiveValue::set(Some(account));
        let invoice = invoice.update(&txn).await?;
        txn.commit().await?;
        Ok(Ok(Freeze::Frozen(invoice)))
    }
}
