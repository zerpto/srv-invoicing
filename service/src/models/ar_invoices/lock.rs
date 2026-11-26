use loco_rs::prelude::*;

use super::{Column, Entity, Model};

impl Model {
    /// Reads the tenant's invoice and locks its row until the transaction
    /// ends, so changes to one invoice happen one after another.
    ///
    /// # Errors
    ///
    /// When the query fails, or the invoice is gone.
    pub(super) async fn lock<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        id: Uuid,
    ) -> Result<Self, DbErr> {
        Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.eq(id))
            .lock_exclusive()
            .one(db)
            .await?
            .ok_or_else(|| DbErr::RecordNotFound("ar_invoices".to_string()))
    }
}
