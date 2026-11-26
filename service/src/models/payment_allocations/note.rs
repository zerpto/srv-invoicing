use loco_rs::prelude::*;

use super::{ActiveModel, DocumentChange, DocumentKind, Entity, Model, Movement};

impl Model {
    /// Records what `change` says about each of its allocations. A row's
    /// flags only ever turn on, so the same event again, or an older one
    /// arriving late, changes nothing that a newer one said.
    ///
    /// Call it under the document's row lock, which puts the events of one
    /// document one after another.
    ///
    /// # Errors
    ///
    /// When a query fails.
    pub async fn note<C: ConnectionTrait>(
        db: &C,
        kind: DocumentKind,
        change: &DocumentChange,
    ) -> Result<(), DbErr> {
        let down_payment = change.movement == Movement::DownPaymentAllocated;
        let applied = change.movement.applies();
        let removed = !applied;
        for allocation in &change.allocations {
            let Some(row) = Entity::find_by_id(allocation.id).one(db).await? else {
                ActiveModel {
                    id: ActiveValue::set(allocation.id),
                    tenant_id: ActiveValue::set(change.tenant_id),
                    document_kind: ActiveValue::set(kind.as_str().to_string()),
                    document_id: ActiveValue::set(change.document_id),
                    payment_id: ActiveValue::set(change.payment_id),
                    amount: ActiveValue::set(allocation.amount),
                    applied: ActiveValue::set(applied),
                    down_payment: ActiveValue::set(down_payment),
                    removed: ActiveValue::set(removed),
                    ..Default::default()
                }
                .insert(db)
                .await?;
                continue;
            };
            if row.tenant_id != change.tenant_id || row.document_id != change.document_id {
                tracing::error!(allocation_id = %allocation.id, "an allocation moved to another document; ignored");
                continue;
            }
            let next = (
                row.applied || applied,
                row.down_payment || down_payment,
                row.removed || removed,
            );
            if next == (row.applied, row.down_payment, row.removed) {
                continue;
            }
            let mut row = row.into_active_model();
            row.applied = ActiveValue::set(next.0);
            row.down_payment = ActiveValue::set(next.1);
            row.removed = ActiveValue::set(next.2);
            row.update(db).await?;
        }
        Ok(())
    }
}
