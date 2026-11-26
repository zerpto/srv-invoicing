use tonic::Status;
use uuid::Uuid;

use super::uuid_field::uuid_field;

/// The most ids one batch call takes, as the contract says.
const MAX_IDS: usize = 500;

/// The ids of a batch request's field `field`: 1 to 500 of them.
///
/// # Errors
///
/// `INVALID_ARGUMENT` naming the field.
pub(super) fn id_list(values: &[String], field: &str) -> Result<Vec<Uuid>, Status> {
    if values.is_empty() || values.len() > MAX_IDS {
        return Err(Status::invalid_argument(format!(
            "`{field}` takes 1 to {MAX_IDS} ids."
        )));
    }
    values
        .iter()
        .map(|value| uuid_field(value, field))
        .collect()
}
