use loco_rs::prelude::*;
use sea_orm::prelude::Decimal;

use super::{Column, DocumentKind, Entity, Model};

impl Model {
    /// What this allocation changes of the paid amount, on top of the bill's
    /// `down_payment_applied`: its amount while applied; less its amount for a
    /// down payment (counted there) taken back; otherwise nothing.
    #[must_use]
    pub fn counts(&self) -> Decimal {
        match (self.down_payment, self.applied, self.removed) {
            (true, _, true) => -self.amount,
            (false, true, false) => self.amount,
            _ => Decimal::ZERO,
        }
    }

    /// The sum of [`Model::counts`] over the document's allocations.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn adjustment<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        kind: DocumentKind,
        document_id: Uuid,
    ) -> Result<Decimal, DbErr> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::DocumentKind.eq(kind.as_str()))
            .filter(Column::DocumentId.eq(document_id))
            .all(db)
            .await?
            .iter()
            .map(Self::counts)
            .sum())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(applied: bool, down_payment: bool, removed: bool) -> Model {
        Model {
            created_at: chrono::Utc::now().into(),
            updated_at: chrono::Utc::now().into(),
            id: Uuid::now_v7(),
            tenant_id: Uuid::now_v7(),
            document_kind: DocumentKind::ApInvoice.as_str().to_string(),
            document_id: Uuid::now_v7(),
            payment_id: Uuid::now_v7(),
            amount: Decimal::from(100),
            applied,
            down_payment,
            removed,
        }
    }

    #[test]
    fn counts_an_applied_allocation_until_it_is_removed() {
        assert_eq!(row(true, false, false).counts(), Decimal::from(100));
        assert_eq!(row(true, false, true).counts(), Decimal::ZERO);
        // The removal arrived first.
        assert_eq!(row(false, false, true).counts(), Decimal::ZERO);
    }

    #[test]
    fn never_counts_a_down_payment_twice() {
        assert_eq!(row(true, true, false).counts(), Decimal::ZERO);
        assert_eq!(row(true, true, true).counts(), Decimal::from(-100));
    }
}
