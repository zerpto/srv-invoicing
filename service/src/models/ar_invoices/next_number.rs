use chrono::NaiveDate;
use loco_rs::prelude::*;

use super::{Column, Entity, Model};

impl Model {
    /// The next number in the tenant's sequence for the year of `date`: `INV-2026-00045`, as the
    /// monolith.
    ///
    /// Two invoices created at once may get the same answer; the unique index refuses the second,
    /// which asks again.
    pub(super) async fn next_number<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        date: NaiveDate,
    ) -> Result<String, DbErr> {
        let prefix = format!("INV-{}-", date.format("%Y"));
        let last = Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Number.starts_with(&prefix))
            .order_by_desc(Column::Number)
            .one(db)
            .await?
            .and_then(|i| i.number[prefix.len()..].parse::<u64>().ok())
            .unwrap_or(0);
        Ok(format!("{prefix}{:05}", last + 1))
    }
}
