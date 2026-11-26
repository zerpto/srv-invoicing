use sea_orm::prelude::Decimal;

/// What a document of `total` still owes when `paid` has been applied to it:
/// never below zero, never above the total.
#[must_use]
pub fn amount_due(total: Decimal, paid: Decimal) -> Decimal {
    (total - paid).min(total).max(Decimal::ZERO)
}
