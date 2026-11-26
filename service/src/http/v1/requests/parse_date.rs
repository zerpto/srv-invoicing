use chrono::NaiveDate;
use zerpto_core::http::{envelope::ErrorDetail, problem::Problem};

/// Reads a validated `YYYY-MM-DD` date of the body field `field`.
///
/// # Errors
///
/// `422` when it is not a date.
pub(super) fn parse_date(value: &str, field: &str) -> Result<NaiveDate, Problem> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").map_err(|_| {
        Problem::validation(vec![ErrorDetail {
            field: Some(field.to_string()),
            message: "Date must be a real date written YYYY-MM-DD.".to_string(),
        }])
    })
}
