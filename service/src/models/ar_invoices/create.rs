use loco_rs::prelude::*;
use sea_orm::SqlErr;

use super::{delivery_claimed::delivery_claimed, ActiveModel, CheckedInvoice, InvoiceError, Model};
use crate::models::Status;

impl Model {
    /// Creates a draft invoice for one customer, numbered in the tenant's
    /// sequence. It owes its whole total. Lines made from deliveries claim
    /// their delivery lines.
    ///
    /// # Errors
    ///
    /// `Ok(Err(InvoiceError::DeliveryAlreadyInvoiced))` when another invoice
    /// claimed one of the delivery lines meanwhile; the outer error is a
    /// failed query.
    pub async fn create(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        invoice: &CheckedInvoice,
    ) -> ModelResult<Result<Self, InvoiceError>> {
        // Numbering again after losing a race for the number is safe; the
        // monolith tried this many times.
        const ATTEMPTS: usize = 3;

        let mut attempt = 1;
        loop {
            match Self::try_create(db, tenant_id, invoice).await {
                Err(err) if delivery_claimed(&err) => {
                    return Ok(Err(InvoiceError::DeliveryAlreadyInvoiced));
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
        invoice: &CheckedInvoice,
    ) -> Result<Result<Self, InvoiceError>, DbErr> {
        let txn = db.begin().await?;
        // The delivery lines were found free before the transaction; checked
        // again here, one request per sales order at a time. The unique
        // claim index stays the last word.
        let claimed: Vec<Uuid> = invoice
            .priced
            .lines
            .iter()
            .filter_map(|line| line.delivery.as_ref().map(|d| d.delivery_line_id))
            .collect();
        if !claimed.is_empty() {
            Self::lock_sales_orders(&txn, tenant_id, &invoice.priced.lines).await?;
            if !Self::held_delivery_lines(&txn, tenant_id, &claimed)
                .await?
                .is_empty()
            {
                return Ok(Err(InvoiceError::DeliveryAlreadyInvoiced));
            }
        }
        let number = Self::next_number(&txn, tenant_id, invoice.invoice_date).await?;
        let created = ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            customer_id: ActiveValue::set(invoice.customer_id),
            number: ActiveValue::set(number),
            status: ActiveValue::set(Status::Draft.as_str().to_string()),
            invoice_date: ActiveValue::set(invoice.invoice_date),
            due_date: ActiveValue::set(invoice.due_date),
            currency: ActiveValue::set(invoice.currency.clone()),
            notes: ActiveValue::set(invoice.notes.clone()),
            subtotal: ActiveValue::set(invoice.priced.subtotal),
            tax_total: ActiveValue::set(invoice.priced.tax_total),
            total: ActiveValue::set(invoice.priced.total),
            amount_due: ActiveValue::set(invoice.priced.total),
            journal_entry_id: ActiveValue::set(None),
            receivable_account_id: ActiveValue::set(None),
            posting_started_at: ActiveValue::set(None),
            ..Default::default()
        }
        .insert(&txn)
        .await?;
        Self::store_lines(&txn, tenant_id, created.id, &invoice.priced.lines).await?;
        txn.commit().await?;
        Ok(Ok(created))
    }
}
