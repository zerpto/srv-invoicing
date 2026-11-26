use tonic::Status;

/// Logs a failure of this service and answers `INTERNAL`, on which every
/// caller fails closed.
pub(super) fn internal_error(err: impl std::fmt::Display) -> Status {
    tracing::error!(error = %err, "gRPC request failed");
    Status::internal("Invoicing could not answer.")
}
