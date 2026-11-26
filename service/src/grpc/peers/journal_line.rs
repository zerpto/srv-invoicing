use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// One debit or credit of a journal entry this service books.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalLine {
    pub account_id: Uuid,
    pub description: Option<String>,
    pub debit: Decimal,
    pub credit: Decimal,
}
