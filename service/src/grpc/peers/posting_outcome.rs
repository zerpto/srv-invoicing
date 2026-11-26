use uuid::Uuid;

/// What accounting did with a journal entry this service asked it to book.
/// Everything but `Posted` booked nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostingOutcome {
    /// Booked, now or by an earlier identical request; the entry's id.
    Posted(Uuid),
    PeriodClosed,
    /// An account is not the tenant's.
    UnknownAccount,
    /// An account is archived or a grouping account.
    AccountNotPostable,
    /// Not the tenant's base currency.
    CurrencyMismatch,
    /// The source already has a different entry.
    SourceConflict,
    /// The source's entry was reversed; it cannot be posted again.
    SourceReversed,
}
