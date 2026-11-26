use loco_rs::prelude::*;
use sea_orm::{prelude::Decimal, QuerySelect};

use super::{Column, Entity, Model};
use crate::models::Status;

impl Model {
    /// What the customer owes on its posted and partly paid invoices.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn unpaid_amount<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        customer_id: Uuid,
    ) -> Result<Decimal, DbErr> {
        Ok(Entity::find()
            .select_only()
            .column(Column::AmountDue)
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::CustomerId.eq(customer_id))
            .filter(Column::Status.is_in([Status::Posted.as_str(), Status::PartiallyPaid.as_str()]))
            .into_tuple::<Decimal>()
            .all(db)
            .await?
            .into_iter()
            .sum())
    }
}
