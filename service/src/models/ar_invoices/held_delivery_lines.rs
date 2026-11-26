use std::collections::HashSet;

use loco_rs::prelude::*;

use super::Model;
use crate::models::ar_invoice_lines::{Column, Entity as Lines};

impl Model {
    /// Which of `delivery_line_ids` the tenant's invoices hold: those on a
    /// line of an invoice that is not void (a draft holds them too), whatever
    /// quantity the line bills. Nothing is asked for an empty list.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn held_delivery_lines<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        delivery_line_ids: &[Uuid],
    ) -> Result<HashSet<Uuid>, DbErr> {
        if delivery_line_ids.is_empty() {
            return Ok(HashSet::new());
        }
        Ok(Lines::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::ActiveDeliveryLineId.is_in(delivery_line_ids.iter().copied()))
            .all(db)
            .await?
            .into_iter()
            .filter_map(|line| line.active_delivery_line_id)
            .collect())
    }
}
