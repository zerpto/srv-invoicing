use std::collections::HashMap;

use zerpto_proto::{
    accounting::v1::PostJournalEntryRequest, payment::v1::ApplyDownPaymentsRequest,
};

/// What a test can change, and read back, while the stand-ins run.
#[derive(Debug, Default)]
pub struct StubState {
    /// Partner, inventory, accounting, order (purchase and sales orders),
    /// fulfillment (receipts and deliveries) and payment answer
    /// `unimplemented`, as while those services do not serve their
    /// contracts. IAM keeps answering.
    pub peers_down: bool,
    /// Accounting refuses to book or reverse: the period is closed.
    pub period_closed: bool,
    /// Accounting books the next entry but its answer is lost (`unavailable`).
    pub lose_next_answer: bool,
    /// The chart has no control accounts.
    pub control_accounts_missing: bool,
    /// What payment applies of a bill's down payments; zero by default.
    pub down_payment: Option<String>,
    /// Every entry accounting booked, by source id, with its entry id.
    pub entries: HashMap<String, (String, PostJournalEntryRequest)>,
    /// The source ids whose entry was reversed.
    pub reversed: Vec<String>,
    /// Every `ApplyDownPayments` received.
    pub down_payment_requests: Vec<ApplyDownPaymentsRequest>,
}
