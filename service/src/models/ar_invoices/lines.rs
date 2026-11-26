use loco_rs::prelude::*;

use super::Model;
use crate::models::ar_invoice_lines::{Column, Entity as Lines, Model as Line};

impl Model {
    /// The invoice's lines, in order.
    pub(super) async fn lines<C: ConnectionTrait>(&self, db: &C) -> Result<Vec<Line>, DbErr> {
        Lines::find()
            .filter(Column::TenantId.eq(self.tenant_id))
            .filter(Column::ArInvoiceId.eq(self.id))
            .order_by_asc(Column::Position)
            .all(db)
            .await
    }
}
