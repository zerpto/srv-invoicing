use zerpto_core::http::problem::Problem;

use crate::models::Status;

/// `?status=` of an invoice or bill list.
///
/// # Errors
///
/// `400 invalid_status`.
pub(super) fn list_status(value: Option<&str>) -> Result<Option<Status>, Problem> {
    value
        .map(|value| {
            Status::parse(value).ok_or_else(|| {
                Problem::bad_request(
                    "invalid_status",
                    "`status` must be `draft`, `posted`, `partially_paid`, `paid` or `void`.",
                )
                .field("status")
            })
        })
        .transpose()
}
