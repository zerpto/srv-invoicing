use zerpto_core::http::problem::Problem;

use crate::models::Sort;

/// `?sort=` of an invoice or bill list.
///
/// # Errors
///
/// `400 invalid_sort`.
pub(super) fn list_sort(value: Option<&str>) -> Result<Sort, Problem> {
    value.map_or_else(
        || Ok(Sort::default()),
        |value| {
            Sort::parse(value).ok_or_else(|| {
                Problem::bad_request(
                    "invalid_sort",
                    "`sort` must be `created_at`, `invoice_date`, `due_date` or `number`, with `-` in front for descending.",
                )
                .field("sort")
            })
        },
    )
}
