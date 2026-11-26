use sea_orm::prelude::Decimal;
use validator::ValidationError;
use zerpto_core::{helpers::parse_amount, validation::failure};

/// A decimal above zero with at most two decimals. Code `invalid_line`.
///
/// # Errors
///
/// `invalid_line`.
pub fn quantity(value: &str) -> Result<(), ValidationError> {
    parse_amount(value)
        .filter(|quantity| *quantity > Decimal::ZERO)
        .map(|_| ())
        .ok_or_else(|| {
            failure(
                "invalid_line",
                "Quantity must be a decimal above zero with at most two decimals.",
            )
        })
}
