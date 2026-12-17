use chrono::NaiveDate;
use loco_rs::prelude::*;

use super::{InvoiceError, Model};
use crate::{
    events,
    models::{ar_invoice_lines, Status},
};

impl Model {
    /// Marks a posted invoice void, owing nothing, frees its delivery lines to be invoiced again
    /// (the lines keep their source), and records `ar_invoice.voided` dated `voided_on` in the same
    /// transaction.
    ///
    /// One already void is returned as it is, and nothing is published again.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` when the invoice can no longer be voided; the outer
    /// error is a failed query.
    pub(super) async fn finish_void(
        &self,
        db: &DatabaseConnection,
        voided_on: NaiveDate,
    ) -> ModelResult<Result<Self, InvoiceError>> {
        let txn = db.begin().await?;
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        match Status::parse(&current.status) {
            Some(Status::Posted) => {}
            Some(Status::Void) => {
                txn.commit().await?;
                return Ok(Ok(current));
            }
            Some(Status::PartiallyPaid | Status::Paid) => {
                return Ok(Err(InvoiceError::PaymentAllocated));
            }
            _ => return Ok(Err(InvoiceError::NotVoidable)),
        }
        let mut invoice = current.into_active_model();
        invoice.status = ActiveValue::set(Status::Void.as_str().to_string());
        invoice.amount_due = ActiveValue::set(Decimal::ZERO);
        let invoice = invoice.update(&txn).await?;
        ar_invoice_lines::Entity::update_many()
            .col_expr(
                ar_invoice_lines::Column::ActiveDeliveryLineId,
                Expr::value(Option::<Uuid>::None),
            )
            .filter(ar_invoice_lines::Column::TenantId.eq(self.tenant_id))
            .filter(ar_invoice_lines::Column::ArInvoiceId.eq(self.id))
            .exec(&txn)
            .await?;
        let lines = invoice.lines(&txn).await?;
        events::ar_invoice_voided(&txn, &invoice, &lines, voided_on).await?;
        txn.commit().await?;
        Ok(Ok(invoice))
    }
}
