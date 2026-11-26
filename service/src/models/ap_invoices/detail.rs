use uuid::Uuid;

use super::{MatchStatus, Model};
use crate::models::ap_invoice_lines;

/// A bill with its lines, in order, and what the lines' receipt snapshots
/// say.
#[derive(Debug)]
pub struct Detail {
    pub bill: Model,
    pub lines: Vec<ap_invoice_lines::Model>,
    /// The goods receipts the lines cover, in the order lines first name them.
    pub receipt_ids: Vec<Uuid>,
    pub match_status: MatchStatus,
}
