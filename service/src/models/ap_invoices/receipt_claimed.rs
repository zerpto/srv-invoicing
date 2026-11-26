use sea_orm::{DbErr, SqlErr};

/// Whether the failure is another bill claiming the same receipt line at
/// once: the unique index on `active_receipt_line_id` lets one win, and the
/// other is told the receipt is billed (the monolith's `claim_clash`).
pub(super) fn receipt_claimed(err: &DbErr) -> bool {
    matches!(
        err.sql_err(),
        Some(SqlErr::UniqueConstraintViolation(text)) if text.contains("active_receipt_line_id")
    )
}
