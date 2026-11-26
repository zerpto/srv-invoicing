use loco_rs::prelude::*;

use super::{BillError, Model};
use crate::models::{ap_invoice_lines, Status};

impl Model {
    /// Marks a posted bill void, owing nothing, and frees its receipts to be
    /// billed again. One already void is returned as it is.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` when the bill can no longer be voided; the outer error
    /// is a failed query.
    pub(super) async fn finish_void(
        &self,
        db: &DatabaseConnection,
    ) -> ModelResult<Result<Self, BillError>> {
        let txn = db.begin().await?;
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        match Status::parse(&current.status) {
            Some(Status::Posted) => {}
            Some(Status::Void) => {
                txn.commit().await?;
                return Ok(Ok(current));
            }
            Some(Status::PartiallyPaid | Status::Paid) => {
                return Ok(Err(BillError::PaymentAllocated));
            }
            _ => return Ok(Err(BillError::NotPosted)),
        }
        let mut bill = current.into_active_model();
        bill.status = ActiveValue::set(Status::Void.as_str().to_string());
        bill.amount_due = ActiveValue::set(Decimal::ZERO);
        let bill = bill.update(&txn).await?;
        ap_invoice_lines::Entity::update_many()
            .col_expr(
                ap_invoice_lines::Column::ActiveReceiptLineId,
                Expr::value(Option::<Uuid>::None),
            )
            .filter(ap_invoice_lines::Column::TenantId.eq(self.tenant_id))
            .filter(ap_invoice_lines::Column::ApInvoiceId.eq(self.id))
            .exec(&txn)
            .await?;
        txn.commit().await?;
        Ok(Ok(bill))
    }
}
