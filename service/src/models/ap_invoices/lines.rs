use loco_rs::prelude::*;

use super::Model;
use crate::models::ap_invoice_lines::{Column, Entity as Lines, Model as Line};

impl Model {
    /// The bill's lines, in order.
    pub(super) async fn lines<C: ConnectionTrait>(&self, db: &C) -> Result<Vec<Line>, DbErr> {
        Lines::find()
            .filter(Column::TenantId.eq(self.tenant_id))
            .filter(Column::ApInvoiceId.eq(self.id))
            .order_by_asc(Column::Position)
            .all(db)
            .await
    }
}
