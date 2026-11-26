use loco_rs::prelude::*;
use sea_orm::{prelude::Decimal, QuerySelect};

use super::{Column, Entity, Model};

impl Model {
    /// What the tenant holds of the customer's money that no invoice took.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn unapplied_amount<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        customer_id: Uuid,
    ) -> Result<Decimal, DbErr> {
        Ok(Entity::find()
            .select_only()
            .column(Column::Amount)
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::CustomerId.eq(customer_id))
            .into_tuple::<Decimal>()
            .all(db)
            .await?
            .into_iter()
            .sum())
    }
}
