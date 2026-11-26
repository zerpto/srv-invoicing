/// What a payment event did to its allocations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Movement {
    /// Applied: a posted payment, or more of one applied by hand.
    Allocated,
    /// Applied by posting a bill (`cause: down_payment`): the reply to
    /// `ApplyDownPayments` already counted it.
    DownPaymentAllocated,
    /// Taken back from a bill (`vendor_payment.allocation_removed`).
    Removed,
    /// The payment was voided, and the allocation with it.
    Voided,
}

impl Movement {
    /// Whether the event applied the allocation.
    #[must_use]
    pub const fn applies(self) -> bool {
        matches!(self, Self::Allocated | Self::DownPaymentAllocated)
    }
}
