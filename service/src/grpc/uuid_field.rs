use tonic::Status;
use uuid::Uuid;

/// The plain lowercase UUID in the request field `field`.
///
/// # Errors
///
/// `INVALID_ARGUMENT` naming the field.
pub(super) fn uuid_field(value: &str, field: &str) -> Result<Uuid, Status> {
    Uuid::parse_str(value)
        .ok()
        .filter(|id| !id.is_nil() && id.to_string() == value)
        .ok_or_else(|| Status::invalid_argument(format!("`{field}` must be a lowercase UUID.")))
}
