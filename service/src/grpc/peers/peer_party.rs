use super::PartyStatus;

/// What this service needs to know about one of partner's customers or
/// vendors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeerParty {
    pub status: PartyStatus,
    /// Days to pay; a document without a due date is due this many days after
    /// its date. Zero when partner does not know the party.
    pub payment_terms_days: u32,
}
