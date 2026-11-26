use super::LineSide;

/// Why the lines or the currency of an invoice or bill were refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineError {
    /// An item that does not exist, or is archived.
    UnknownItem,
    /// There are no tax rates yet, so any tax rate id is unknown.
    UnknownTaxRate,
    /// A line account that does not exist, cannot be posted to, or is missing
    /// with nothing to take it from.
    UnknownAccount(LineSide),
    /// Not in the tenant's base currency.
    CurrencyMismatch(LineSide),
    /// A quantity, price or total too large to store.
    AmountTooLarge,
}
