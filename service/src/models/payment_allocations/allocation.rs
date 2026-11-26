use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// One allocation of a payment, as its event names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Allocation {
    pub id: Uuid,
    /// Above zero.
    pub amount: Decimal,
}
