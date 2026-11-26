use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};
use serde_json::Value;
use zerpto_core::events::outbox;

/// The `data` of every `amount_due_changed` recorded for the invoice or bill
/// with the plain id `id`, oldest first. `kind` is `ar` or `ap`.
pub async fn due_events(db: &DatabaseConnection, kind: &str, id: &str) -> Vec<Value> {
    let subject = format!("zerpto.invoicing.{kind}_invoice.amount_due_changed");
    outbox::Entity::find()
        .filter(outbox::Column::Subject.eq(subject))
        .order_by_asc(outbox::Column::Id)
        .all(db)
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.payload["data"].clone())
        .filter(|data| data["invoice_id"] == id)
        .collect()
}
