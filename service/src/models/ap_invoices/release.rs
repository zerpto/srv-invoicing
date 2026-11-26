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
            let mut bill = current.into_active_model();
            bill.posting_started_at = ActiveValue::set(None);
            bill.payable_account_id = ActiveValue::set(None);
            bill.update(&txn).await?;
        }
        txn.commit().await?;
        Ok(())
    }
}
