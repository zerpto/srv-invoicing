use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::InvoiceError;
use crate::grpc::peers::{self, PartyStatus};

/// [`super::check_customer::check_customer`] for a plain UUID, such as the
/// customer of a sales order. Returns the payment terms in days.
///
/// # Errors
///
/// `422 unknown_customer` or `customer_archived`, `503 dependency_unavailable`.
pub(super) async fn check_customer_id(
    ctx: &AppContext,
    tenant_id: Uuid,
    customer_id: Uuid,
) -> Result<u32, Problem> {
    let customer = peers::customer(ctx, tenant_id, customer_id).await?;
    match customer.status {
        PartyStatus::Active => Ok(customer.payment_terms_days),
        PartyStatus::Archived => Err(InvoiceError::CustomerArchived.into()),
        PartyStatus::NotFound => Err(InvoiceError::UnknownCustomer.into()),
    }
}
