use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;

use super::BillError;
use crate::{
    grpc::peers::{self, PartyStatus},
    http::IdKind,
};

/// A vendor of the tenant, as the monolith's `vendor`: partner must know it.
/// An archived vendor can still be billed. Returns it with its payment terms
/// in days.
///
/// # Errors
///
/// `422 unknown_vendor`, `503 dependency_unavailable`.
pub(super) async fn check_vendor(
    ctx: &AppContext,
    tenant_id: Uuid,
    api_id: &str,
) -> Result<(Uuid, u32), Problem> {
    let id = IdKind::Vendor
        .ids()
        .parse(api_id)
        .ok_or(BillError::UnknownVendor)?;
    let vendor = peers::vendor(ctx, tenant_id, id).await?;
    match vendor.status {
        PartyStatus::Active | PartyStatus::Archived => Ok((id, vendor.payment_terms_days)),
        PartyStatus::NotFound => Err(BillError::UnknownVendor.into()),
    }
}
