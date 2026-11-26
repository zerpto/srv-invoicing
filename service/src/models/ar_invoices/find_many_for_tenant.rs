use loco_rs::prelude::*;

use super::{Column, Entity, Model};

impl Model {
    /// The tenant's invoices among `ids`, in no particular order. An id the
    /// tenant does not have is left out.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_many_for_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        ids: &[Uuid],
    ) -> Result<Vec<Self>, DbErr> {
        Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.is_in(ids.iter().copied()))
            .all(db)
            .await
    }
}
