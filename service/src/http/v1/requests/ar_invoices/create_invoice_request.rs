use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;
use zerpto_core::{helpers::non_blank, http::problem::Problem};

use crate::{
    http::v1::requests::{parse_date::parse_date, InvoiceLineRequest},
    models::ar_invoices::NewInvoice,
};

/// `POST /v1/ar/invoices` (`ArInvoiceInput`).
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateInvoiceRequest {
    pub customer_id: String,
    #[validate(custom(function = "zerpto_core::validation::rules::date"))]
    pub invoice_date: String,
    /// Defaults from the customer's payment terms.
    #[validate(custom(function = "crate::http::v1::requests::rules::optional_date"))]
    pub due_date: Option<String>,
    #[validate(custom(function = "crate::http::v1::requests::rules::currency"))]
    pub currency: String,
    pub notes: Option<String>,
    #[validate(
        length(min = 1, message = "An invoice needs at least one line."),
        nested
    )]
    pub lines: Vec<InvoiceLineRequest>,
}

impl CreateInvoiceRequest {
    /// The checked body as the model takes it.
    ///
    /// # Errors
    ///
    /// `422` for a value that does not parse.
    pub fn into_domain(self) -> Result<NewInvoice, Problem> {
        Ok(NewInvoice {
            customer_id: self.customer_id.trim().to_string(),
            invoice_date: parse_date(&self.invoice_date, "invoice_date")?,
            due_date: non_blank(self.due_date)
                .map(|date| parse_date(&date, "due_date"))
                .transpose()?,
            currency: self.currency.trim().to_uppercase(),
            notes: non_blank(self.notes),
            lines: InvoiceLineRequest::all_into_domain(self.lines)?,
        })
    }
}
