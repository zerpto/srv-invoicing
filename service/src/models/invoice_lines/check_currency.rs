use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::{LineError, LineSide};
use crate::grpc::peers;

/// Invoices and bills are in the tenant's base currency, which IAM holds.
///
/// # Errors
///
/// `422 currency_mismatch`, or `503 dependency_unavailable`.
pub async fn check_currency(
    ctx: &AppContext,
    tenant_id: Uuid,
    currency: &str,
    side: LineSide,
) -> Result<(), Problem> {
    if currency != peers::tenant(ctx, tenant_id).await?.base_currency {
        return Err(LineError::CurrencyMismatch(side).into());
    }
    Ok(())
}
