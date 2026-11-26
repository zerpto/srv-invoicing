use sea_orm::prelude::Decimal;

/// What payment did with the down payments of a bill. Everything but
/// `Applied` applied nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownPaymentOutcome {
    /// Applied (possibly nothing): the amount taken off the bill.
    Applied(Decimal),
    PeriodClosed,
    PayableAccountMissing,
    AdvanceAccountMissing,
    CurrencyMismatch,
}
