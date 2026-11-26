use loco_rs::prelude::*;
use sea_orm::{prelude::Decimal, SqlErr};

use super::{ActiveModel, Model};

impl Model {
    /// Records what payment `payment_id` left unallocated. A payment already
    /// recorded is left as it is (it is posted once).
    ///
    /// # Errors
    ///
    /// When the insert fails for any other reason.
    pub async fn record<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        payment_id: Uuid,
        customer_id: Uuid,
        amount: Decimal,
    ) -> Result<(), DbErr> {
        let row = ActiveModel {
            id: ActiveValue::set(payment_id),
            tenant_id: ActiveValue::set(tenant_id),
            customer_id: ActiveValue::set(customer_id),
            amount: ActiveValue::set(amount),
            ..Default::default()
        };
        match row.insert(db).await {
            Ok(_) => Ok(()),
            Err(err) if matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => {
                Ok(())
            }
            Err(err) => Err(err),
        }
    }
}
