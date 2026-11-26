use loco_rs::prelude::*;

use super::{Column, Entity, Model};

impl Model {
    /// The tenant's file with this `id`.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_for_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        id: Uuid,
    ) -> Result<Option<Self>, DbErr> {
        Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.eq(id))
            .one(db)
            .await
    }
}
