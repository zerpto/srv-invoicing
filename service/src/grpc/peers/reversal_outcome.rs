/// What accounting did with a reversal this service asked for. Everything but
/// `Reversed` booked nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReversalOutcome {
    /// Reversed, now or by an earlier call.
    Reversed,
    PeriodClosed,
    /// The source has no entry.
    NotFound,
}
