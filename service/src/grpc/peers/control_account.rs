use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::{
    accounts_client::AccountsClient, ControlAccountRole, GetControlAccountsRequest,
};

use super::{Peer, PeerClients};

/// The account that fills `role` in the tenant's books (Accounts Receivable for invoices, Accounts
/// Payable for bills), from accounting.
///
/// `None` when the chart has none, or the one it has does not accept postings: the monolith's
/// "account missing".
///
/// # Errors
///
/// `503 dependency_unavailable`.
pub async fn control_account(
    ctx: &AppContext,
    tenant_id: Uuid,
    role: ControlAccountRole,
) -> Result<Option<Uuid>, Problem> {
    let mut client = AccountsClient::new(PeerClients::require(ctx, Peer::Accounting)?.accounting);
    let reply = client
        .get_control_accounts(GetControlAccountsRequest {
            tenant_id: tenant_id.to_string(),
            roles: vec![role.into()],
        })
        .await
        .map_err(|status| Peer::Accounting.failed(&status))?
        .into_inner();
    let account = reply
        .control_accounts
        .into_iter()
        .find(|account| account.role() == role)
        .ok_or_else(|| Peer::Accounting.malformed("no answer for the control account role"))?;
    match (account.account_id, account.accepts_postings) {
        (Some(id), true) => Uuid::parse_str(&id)
            .map(Some)
            .map_err(|_| Peer::Accounting.malformed("malformed control account id")),
        _ => Ok(None),
    }
}
