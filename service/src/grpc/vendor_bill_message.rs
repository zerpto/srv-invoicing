use tonic::Status;
use zerpto_core::helpers::format_amount;
use zerpto_proto::invoicing::v1::{VendorBill, VendorBillStatus};

use super::internal_error::internal_error;
use crate::models::{ap_invoices, Status as DocumentStatus};

/// A bill as `zerpto.invoicing.v1` describes it. A draft whose posting has
/// started is still a draft.
///
/// # Errors
///
/// `INTERNAL` for a stored status this service does not know.
pub(super) fn vendor_bill_message(bill: &ap_invoices::Model) -> Result<VendorBill, Status> {
    let status = match DocumentStatus::parse(&bill.status)
        .ok_or_else(|| internal_error(format!("unknown bill status `{}`", bill.status)))?
    {
        DocumentStatus::Draft => VendorBillStatus::Draft,
        DocumentStatus::Posted => VendorBillStatus::Posted,
        DocumentStatus::PartiallyPaid => VendorBillStatus::PartiallyPaid,
        DocumentStatus::Paid => VendorBillStatus::Paid,
        DocumentStatus::Void => VendorBillStatus::Void,
    };
    Ok(VendorBill {
        bill_id: bill.id.to_string(),
        vendor_id: bill.vendor_id.to_string(),
        status: status.into(),
        currency: bill.currency.clone(),
        total: format_amount(&bill.total),
        amount_due: format_amount(&bill.amount_due),
        number: bill.number.clone(),
    })
}
