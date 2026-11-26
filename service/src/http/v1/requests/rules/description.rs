use validator::ValidationError;
use zerpto_core::validation::failure;

/// A line's description is not blank. Code `invalid_line`.
///
/// # Errors
///
/// `invalid_line`.
pub fn description(value: &str) -> Result<(), ValidationError> {
    if value.trim().is_empty() {
        Err(failure("invalid_line", "Each line needs a description."))
    } else {
        Ok(())
    }
}
