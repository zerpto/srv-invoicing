use tonic::Status;
use zerpto_core::helpers::format_amount;
use zerpto_proto::invoicing::v1::{CustomerInvoice, CustomerInvoiceStatus};

use super::internal_error::internal_error;
use crate::models::{ar_invoices, Status as DocumentStatus};

/// An invoice as `zerpto.invoicing.v1` describes it. A draft whose posting has
/// started is still a draft.
///
/// # Errors
///
/// `INTERNAL` for a stored status this service does not know.
pub(super) fn customer_invoice_message(
    invoice: &ar_invoices::Model,
) -> Result<CustomerInvoice, Status> {
    let status = match DocumentStatus::parse(&invoice.status)
        .ok_or_else(|| internal_error(format!("unknown invoice status `{}`", invoice.status)))?
    {
        DocumentStatus::Draft => CustomerInvoiceStatus::Draft,
        DocumentStatus::Posted => CustomerInvoiceStatus::Posted,
        DocumentStatus::PartiallyPaid => CustomerInvoiceStatus::PartiallyPaid,
        DocumentStatus::Paid => CustomerInvoiceStatus::Paid,
        DocumentStatus::Void => CustomerInvoiceStatus::Void,
    };
    Ok(CustomerInvoice {
        invoice_id: invoice.id.to_string(),
        customer_id: invoice.customer_id.to_string(),
        status: status.into(),
        currency: invoice.currency.clone(),
        total: format_amount(&invoice.total),
        amount_due: format_amount(&invoice.amount_due),
        number: invoice.number.clone(),
    })
}
