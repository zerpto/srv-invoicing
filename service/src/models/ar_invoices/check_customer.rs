use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{check_customer_id::check_customer_id, InvoiceError};
use crate::http::IdKind;

/// A customer the invoice can be issued to, as the monolith's `customer`:
/// partner must know it in the tenant and it must not be archived. Returns
/// it with its payment terms in days.
///
/// # Errors
///
/// `422 unknown_customer` or `customer_archived`, `503 dependency_unavailable`.
pub(super) async fn check_customer(
    ctx: &AppContext,
    tenant_id: Uuid,
    api_id: &str,
) -> Result<(Uuid, u32), Problem> {
    let id = IdKind::Customer
        .ids()
        .parse(api_id)
        .ok_or(InvoiceError::UnknownCustomer)?;
    Ok((id, check_customer_id(ctx, tenant_id, id).await?))
}
