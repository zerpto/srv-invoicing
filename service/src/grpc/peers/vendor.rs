use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::partner::v1::{vendors_client::VendorsClient, GetVendorRequest, VendorStatus};

use super::{PartyStatus, Peer, PeerClients, PeerParty};

/// Whether the tenant's vendor exists, and its payment terms, from partner.
///
/// # Errors
///
/// `503 dependency_unavailable`.
pub async fn vendor(
    ctx: &AppContext,
    tenant_id: Uuid,
    vendor_id: Uuid,
) -> Result<PeerParty, Problem> {
    let mut client = VendorsClient::new(PeerClients::require(ctx, Peer::Partner)?.partner);
    let reply = client
        .get_vendor(GetVendorRequest {
            tenant_id: tenant_id.to_string(),
            vendor_id: vendor_id.to_string(),
        })
        .await
        .map_err(|status| Peer::Partner.failed(&status))?
        .into_inner();
    let status = match reply.status() {
        VendorStatus::Active => PartyStatus::Active,
        VendorStatus::Archived => PartyStatus::Archived,
        VendorStatus::NotFound => PartyStatus::NotFound,
        VendorStatus::Unspecified => {
            return Err(Peer::Partner.malformed("vendor status unspecified"));
        }
    };
    let payment_terms_days = match (status, reply.vendor) {
        (PartyStatus::NotFound, _) => 0,
        (_, Some(vendor)) => vendor.payment_terms_days,
        (_, None) => return Err(Peer::Partner.malformed("vendor without details")),
    };
    Ok(PeerParty {
        status,
        payment_terms_days,
    })
}
