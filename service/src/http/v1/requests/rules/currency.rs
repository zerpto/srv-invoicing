use validator::ValidationError;
use zerpto_core::validation::failure;

/// A three-letter ISO 4217 code, in any case. Code `invalid_currency`.
///
/// # Errors
///
/// `invalid_currency`.
pub fn currency(value: &str) -> Result<(), ValidationError> {
    let code = value.trim();
    if code.len() == 3 && code.chars().all(|c| c.is_ascii_alphabetic()) {
        Ok(())
    } else {
        Err(failure(
            "invalid_currency",
            "Currency must be a three-letter ISO 4217 code.",
        ))
    }
}
