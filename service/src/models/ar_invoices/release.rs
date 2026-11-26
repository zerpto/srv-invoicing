use loco_rs::prelude::*;

use super::Model;
use crate::models::Status;

impl Model {
    /// Unfreezes a draft accounting refused to book, so it can be fixed:
    /// nothing was booked for it.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub(super) async fn release(&self, db: &DatabaseConnection) -> ModelResult<()> {
        let txn = db.begin().await?;
        let current = Self::lock(&txn, self.tenant_id, self.id).await?;
        if current.status == Status::Draft.as_str() {
            let mut invoice = current.into_active_model();
            invoice.posting_started_at = ActiveValue::set(None);
            invoice.receivable_account_id = ActiveValue::set(None);
            invoice.update(&txn).await?;
        }
        txn.commit().await?;
        Ok(())
    }
}
