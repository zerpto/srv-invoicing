use std::collections::HashMap;

use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::{accounts_client::AccountsClient, BatchGetAccountsRequest};

use super::{Peer, PeerClients};

/// Whether each of the tenant's accounts among `account_ids` (no duplicates)
/// accepts postings, from accounting. An id the tenant does not have is left
/// out. Nothing is asked for an empty list.
///
/// # Errors
///
/// `503 dependency_unavailable`.
pub async fn postable_accounts(
    ctx: &AppContext,
    tenant_id: Uuid,
    account_ids: &[Uuid],
) -> Result<HashMap<Uuid, bool>, Problem> {
    // The most ids the contract takes in one call.
    const BATCH: usize = 500;

    let mut found = HashMap::new();
    if account_ids.is_empty() {
        return Ok(found);
    }
    let mut client = AccountsClient::new(PeerClients::require(ctx, Peer::Accounting)?.accounting);
    for batch in account_ids.chunks(BATCH) {
        let reply = client
            .batch_get_accounts(BatchGetAccountsRequest {
                tenant_id: tenant_id.to_string(),
                account_ids: batch.iter().map(Uuid::to_string).collect(),
            })
            .await
            .map_err(|status| Peer::Accounting.failed(&status))?
            .into_inner();
        for account in reply.accounts {
            let id = Uuid::parse_str(&account.account_id)
                .map_err(|_| Peer::Accounting.malformed("malformed account id"))?;
            found.insert(id, account.accepts_postings);
        }
    }
    Ok(found)
}
