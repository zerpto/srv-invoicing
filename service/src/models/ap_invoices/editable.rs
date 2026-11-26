use super::{BillError, Model};
use crate::models::Status;

impl Model {
    /// Whether the bill can be edited: a draft whose posting has not started.
    ///
    /// # Errors
    ///
    /// [`BillError::NotEditable`] or [`BillError::BeingPosted`].
    pub fn editable(&self) -> Result<(), BillError> {
        if self.status != Status::Draft.as_str() {
            Err(BillError::NotEditable)
        } else if self.posting_started_at.is_some() {
            Err(BillError::BeingPosted)
        } else {
            Ok(())
        }
    }
}
