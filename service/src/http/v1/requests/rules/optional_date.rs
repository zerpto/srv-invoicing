use validator::ValidationError;

/// A `YYYY-MM-DD` date, or blank for none. Code `invalid_date`.
///
/// # Errors
///
/// `invalid_date`.
pub fn optional_date(value: &str) -> Result<(), ValidationError> {
    let value = value.trim();
    if value.is_empty() {
        Ok(())
    } else {
        zerpto_core::validation::rules::date(value)
    }
}
