use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::partner::v1::{
    customers_client::CustomersClient, CustomerStatus, GetCustomerRequest,
};

use super::{PartyStatus, Peer, PeerClients, PeerParty};

/// Whether the tenant's customer exists and can take new documents, and its
/// payment terms, from partner.
///
/// # Errors
///
/// `503 dependency_unavailable`.
pub async fn customer(
    ctx: &AppContext,
    tenant_id: Uuid,
    customer_id: Uuid,
) -> Result<PeerParty, Problem> {
    let mut client = CustomersClient::new(PeerClients::require(ctx, Peer::Partner)?.partner);
    let reply = client
        .get_customer(GetCustomerRequest {
            tenant_id: tenant_id.to_string(),
            customer_id: customer_id.to_string(),
        })
        .await
        .map_err(|status| Peer::Partner.failed(&status))?
        .into_inner();
    let status = match reply.status() {
        CustomerStatus::Active => PartyStatus::Active,
        CustomerStatus::Archived => PartyStatus::Archived,
        CustomerStatus::NotFound => PartyStatus::NotFound,
        CustomerStatus::Unspecified => {
            return Err(Peer::Partner.malformed("customer status unspecified"));
        }
    };
    let payment_terms_days = match (status, reply.customer) {
        (PartyStatus::NotFound, _) => 0,
        (_, Some(customer)) => customer.payment_terms_days,
        (_, None) => return Err(Peer::Partner.malformed("customer without details")),
    };
    Ok(PeerParty {
        status,
        payment_terms_days,
    })
}
