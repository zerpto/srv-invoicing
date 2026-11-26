use super::{InvoiceError, Model};
use crate::models::Status;

impl Model {
    /// Whether the invoice can be edited: a draft whose posting has not
    /// started.
    ///
    /// # Errors
    ///
    /// [`InvoiceError::NotEditable`] or [`InvoiceError::BeingPosted`].
    pub fn editable(&self) -> Result<(), InvoiceError> {
        if self.status != Status::Draft.as_str() {
            Err(InvoiceError::NotEditable)
        } else if self.posting_started_at.is_some() {
            Err(InvoiceError::BeingPosted)
        } else {
            Ok(())
        }
    }
}
