use chrono::NaiveDate;
use uuid::Uuid;
use zerpto_proto::accounting::v1::JournalSourceType;

use super::JournalLine;

/// The journal entry of one invoice or bill. The same document always gives
/// the same posting, so a retry is recognised by accounting as a repeat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalPosting {
    pub tenant_id: Uuid,
    /// `AR_INVOICE` or `AP_INVOICE`.
    pub source_type: JournalSourceType,
    /// The invoice's or bill's id.
    pub source_id: Uuid,
    pub date: NaiveDate,
    pub description: String,
    pub currency: String,
    pub lines: Vec<JournalLine>,
}
