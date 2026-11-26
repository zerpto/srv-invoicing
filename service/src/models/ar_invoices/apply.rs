use std::collections::HashSet;

use loco_rs::prelude::*;

use super::{delivery_claimed::delivery_claimed, CheckedChanges, InvoiceError, Model};
use crate::models::ar_invoice_lines;

impl Model {
    /// Changes a draft; new lines replace the old ones and bring new totals.
    /// Kept lines keep their ids and sources; a line left out is removed and
    /// frees its delivery line.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why the change was refused; the outer error is a
    /// failed query.
    pub async fn apply(
        self,
        db: &DatabaseConnection,
        changes: CheckedChanges,
    ) -> ModelResult<Result<Self, InvoiceError>> {
        match self.try_apply(db, changes).await {
            // A kept line only ever holds its own delivery line, so this is
            // not expected; answered as the claim it is.
            Err(err) if delivery_claimed(&err) => Ok(Err(InvoiceError::DeliveryAlreadyInvoiced)),
            result => Ok(result?),
        }
    }

    async fn try_apply(
        &self,
        db: &DatabaseConnection,
        changes: CheckedChanges,
    ) -> Result<Result<Self, InvoiceError>, DbErr> {
        let txn = db.begin().await?;
        // Checked again under the lock: the invoice may have moved on while
        // the peers were being asked.
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        if let Err(err) = current.editable() {
            return Ok(Err(err));
        }
        let mut invoice = current.into_active_model();
        if let Some(customer_id) = changes.customer_id {
            invoice.customer_id = ActiveValue::set(customer_id);
        }
        if let Some(priced) = changes.priced {
            // A line kept may have been removed by a change that won the
            // lock meanwhile.
            let stored: HashSet<Uuid> = self.lines(&txn).await?.into_iter().map(|l| l.id).collect();
            if priced
                .lines
                .iter()
                .filter_map(|line| line.id)
                .any(|id| !stored.contains(&id))
            {
                return Ok(Err(InvoiceError::UnknownInvoiceLine));
            }
            ar_invoice_lines::Entity::delete_many()
                .filter(ar_invoice_lines::Column::TenantId.eq(self.tenant_id))
                .filter(ar_invoice_lines::Column::ArInvoiceId.eq(self.id))
                .exec(&txn)
                .await?;
            Self::store_lines(&txn, self.tenant_id, self.id, &priced.lines).await?;
            invoice.subtotal = ActiveValue::set(priced.subtotal);
            invoice.tax_total = ActiveValue::set(priced.tax_total);
            invoice.total = ActiveValue::set(priced.total);
            invoice.amount_due = ActiveValue::set(priced.total);
        }
        if let Some(date) = changes.invoice_date {
            invoice.invoice_date = ActiveValue::set(date);
        }
        if let Some(date) = changes.due_date {
            invoice.due_date = ActiveValue::set(date);
        }
        if let Some(currency) = changes.currency {
            invoice.currency = ActiveValue::set(currency);
        }
        if let Some(notes) = changes.notes {
            invoice.notes = ActiveValue::set(notes);
        }
        let invoice = invoice.update(&txn).await?;
        txn.commit().await?;
        Ok(Ok(invoice))
    }
}
