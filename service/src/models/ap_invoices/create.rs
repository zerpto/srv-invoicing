use loco_rs::prelude::*;
use sea_orm::SqlErr;

use super::{
    check_document::check_document, receipt_claimed::receipt_claimed, ActiveModel, BillError,
    CheckedBill, Model,
};
use crate::models::Status;

impl Model {
    /// Creates a draft bill for one vendor, numbered in the tenant's
    /// sequence. It owes its whole total.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` for a file that is unknown or used, or a receipt another
    /// bill claimed meanwhile; the outer error is a failed query.
    pub async fn create(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        bill: &CheckedBill,
    ) -> ModelResult<Result<Self, BillError>> {
        // Numbering again after losing a race for the number is safe; the
        // monolith tried this many times.
        const ATTEMPTS: usize = 3;

        let mut attempt = 1;
        loop {
            match Self::try_create(db, tenant_id, bill).await {
                Err(err) if receipt_claimed(&err) => {
                    return Ok(Err(BillError::ReceiptAlreadyBilled));
                }
                Err(err)
                    if attempt < ATTEMPTS
                        && matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) =>
                {
                    attempt += 1;
                }
                result => return Ok(result?),
            }
        }
    }

    async fn try_create(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        bill: &CheckedBill,
    ) -> Result<Result<Self, BillError>, DbErr> {
        let txn = db.begin().await?;
        if let Some(document_id) = bill.document_id {
            if let Err(err) = check_document(&txn, tenant_id, document_id, None).await? {
                return Ok(Err(err));
            }
        }
        let number = Self::next_number(&txn, tenant_id, bill.invoice_date).await?;
        let created = ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            vendor_id: ActiveValue::set(bill.vendor_id),
            number: ActiveValue::set(number),
            vendor_invoice_number: ActiveValue::set(bill.vendor_invoice_number.clone()),
            status: ActiveValue::set(Status::Draft.as_str().to_string()),
            invoice_date: ActiveValue::set(bill.invoice_date),
            due_date: ActiveValue::set(bill.due_date),
            currency: ActiveValue::set(bill.currency.clone()),
            notes: ActiveValue::set(bill.notes.clone()),
            subtotal: ActiveValue::set(bill.priced.subtotal),
            tax_total: ActiveValue::set(bill.priced.tax_total),
            total: ActiveValue::set(bill.priced.total),
            amount_due: ActiveValue::set(bill.priced.total),
            apply_down_payments: ActiveValue::set(bill.apply_down_payments),
            down_payment_applied: ActiveValue::set(Decimal::ZERO),
            document_id: ActiveValue::set(bill.document_id),
            journal_entry_id: ActiveValue::set(None),
            payable_account_id: ActiveValue::set(None),
            posting_started_at: ActiveValue::set(None),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        Self::store_lines(&txn, tenant_id, created.id, &bill.priced.lines).await?;
        txn.commit().await?;
        Ok(Ok(created))
    }
}
