use sea_orm::prelude::Decimal;

use super::{LineError, PricedLine};

/// An invoice's or bill's lines once checked, with totals.
#[derive(Debug, Clone)]
pub struct PricedLines {
    pub lines: Vec<PricedLine>,
    pub subtotal: Decimal,
    pub tax_total: Decimal,
    pub total: Decimal,
}

impl PricedLines {
    /// Adds up the lines.
    ///
    /// # Errors
    ///
    /// [`LineError::AmountTooLarge`] when an amount does not fit the
    /// `numeric(19,2)` columns.
    pub fn of(lines: Vec<PricedLine>) -> Result<Self, LineError> {
        // 17 digits before the point.
        let limit = Decimal::from(100_000_000_000_000_000_i64);
        let sum = |amounts: Vec<Decimal>| {
            amounts
                .into_iter()
                .try_fold(Decimal::ZERO, |sum, amount| sum.checked_add(amount))
                .filter(|sum| *sum < limit)
                .ok_or(LineError::AmountTooLarge)
        };
        if lines.iter().any(|l| {
            l.quantity >= limit || l.unit_price >= limit || l.subtotal >= limit || l.tax >= limit
        }) {
            return Err(LineError::AmountTooLarge);
        }
        let subtotal = sum(lines.iter().map(|l| l.subtotal).collect())?;
        let tax_total = sum(lines.iter().map(|l| l.tax).collect())?;
        let total = sum(vec![subtotal, tax_total])?;
        Ok(Self {
            lines,
            subtotal,
            tax_total,
            total,
        })
    }
}
