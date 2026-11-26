use sea_orm::{DbErr, SqlErr};

/// Whether the failure is another invoice claiming the same delivery line at
/// once: the unique index on `(tenant_id, active_delivery_line_id)` lets one
/// win, and the other is told the delivery is invoiced.
pub(super) fn delivery_claimed(err: &DbErr) -> bool {
    matches!(
        err.sql_err(),
        Some(SqlErr::UniqueConstraintViolation(text)) if text.contains("active_delivery_line_id")
    )
}
