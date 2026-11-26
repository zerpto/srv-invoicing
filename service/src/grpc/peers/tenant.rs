use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::iam::v1::{tenants_client::TenantsClient, GetTenantRequest};

use super::{Peer, PeerClients, TenantSettings};

/// The tenant's base currency and timezone, from IAM. A timezone IAM sends
/// that this service cannot read falls back to `Asia/Jakarta`, as in the
/// monolith.
///
/// # Errors
///
/// `503 dependency_unavailable` when IAM cannot answer, does not know the tenant or
/// names no currency.
pub async fn tenant(ctx: &AppContext, tenant_id: Uuid) -> Result<TenantSettings, Problem> {
    let mut client = TenantsClient::new(PeerClients::require(ctx, Peer::Iam)?.iam);
    let reply = client
        .get_tenant(GetTenantRequest {
            tenant_id: tenant_id.to_string(),
        })
        .await
        .map_err(|status| Peer::Iam.failed(&status))?
        .into_inner();
    if !reply.found || reply.base_currency.is_empty() {
        tracing::error!(%tenant_id, found = reply.found, "iam gave no base currency");
        return Err(Peer::Iam.unavailable());
    }
    let timezone = reply.timezone.parse().unwrap_or_else(|_| {
        tracing::warn!(%tenant_id, timezone = %reply.timezone, "unknown timezone; using Asia/Jakarta");
        chrono_tz::Asia::Jakarta
    });
    Ok(TenantSettings {
        base_currency: reply.base_currency,
        timezone,
    })
}
