use loco_rs::prelude::*;

use super::{
    check_document::check_document, receipt_claimed::receipt_claimed, BillError, CheckedChanges,
    Model,
};
use crate::models::ap_invoice_lines;

impl Model {
    /// Changes a draft; new lines replace the old ones and bring new totals.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why the change was refused; the outer error is a
    /// failed query.
    pub async fn apply(
        self,
        db: &DatabaseConnection,
        changes: CheckedChanges,
    ) -> ModelResult<Result<Self, BillError>> {
        match self.try_apply(db, changes).await {
            Err(err) if receipt_claimed(&err) => Ok(Err(BillError::ReceiptAlreadyBilled)),
            result => Ok(result?),
        }
    }

    async fn try_apply(
        &self,
        db: &DatabaseConnection,
        changes: CheckedChanges,
    ) -> Result<Result<Self, BillError>, DbErr> {
        let txn = db.begin().await?;
        // Checked again under the lock: the bill may have moved on while the
        // peers were being asked.
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        if let Err(err) = current.editable() {
            return Ok(Err(err));
        }
        if let Some(Some(document_id)) = changes.document_id {
            if let Err(err) =
                check_document(&txn, self.tenant_id, document_id, Some(self.id)).await?
            {
                return Ok(Err(err));
            }
        }
        let mut bill = current.into_active_model();
        if let Some(vendor_id) = changes.vendor_id {
            bill.vendor_id = ActiveValue::set(vendor_id);
        }
        if let Some(priced) = changes.priced {
            ap_invoice_lines::Entity::delete_many()
                .filter(ap_invoice_lines::Column::TenantId.eq(self.tenant_id))
                .filter(ap_invoice_lines::Column::ApInvoiceId.eq(self.id))
                .exec(&txn)
                .await?;
            Self::store_lines(&txn, self.tenant_id, self.id, &priced.lines).await?;
            bill.subtotal = ActiveValue::set(priced.subtotal);
            bill.tax_total = ActiveValue::set(priced.tax_total);
            bill.total = ActiveValue::set(priced.total);
            bill.amount_due = ActiveValue::set(priced.total);
        }
        if let Some(date) = changes.invoice_date {
            bill.invoice_date = ActiveValue::set(date);
        }
        if let Some(date) = changes.due_date {
            bill.due_date = ActiveValue::set(date);
        }
        if let Some(number) = changes.vendor_invoice_number {
            bill.vendor_invoice_number = ActiveValue::set(number);
        }
        if let Some(currency) = changes.currency {
            bill.currency = ActiveValue::set(currency);
        }
        if let Some(notes) = changes.notes {
            bill.notes = ActiveValue::set(notes);
        }
        if let Some(apply) = changes.apply_down_payments {
            bill.apply_down_payments = ActiveValue::set(apply);
        }
        if let Some(document_id) = changes.document_id {
            bill.document_id = ActiveValue::set(document_id);
        }
        let bill = bill.update(&txn).await?;
        txn.commit().await?;
        Ok(Ok(bill))
    }
}
