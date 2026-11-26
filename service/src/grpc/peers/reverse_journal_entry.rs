use chrono::NaiveDate;
use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::problem::Problem;
use zerpto_proto::accounting::v1::{
    journal_entries_client::JournalEntriesClient, JournalReversalOutcome, JournalSourceType,
    ReverseJournalEntryRequest,
};

use super::{Peer, PeerClients, ReversalOutcome};

/// Reverses the entry of the source document `source_id` in accounting,
/// dated `date`. A source is reversed at most once, so repeating it is safe.
///
/// # Errors
///
/// `503 dependency_unavailable`.
pub async fn reverse_journal_entry(
    ctx: &AppContext,
    tenant_id: Uuid,
    source_type: JournalSourceType,
    source_id: Uuid,
    date: NaiveDate,
) -> Result<ReversalOutcome, Problem> {
    let mut client =
        JournalEntriesClient::new(PeerClients::require(ctx, Peer::Accounting)?.accounting);
    let reply = client
        .reverse_journal_entry(ReverseJournalEntryRequest {
            tenant_id: tenant_id.to_string(),
            source_type: source_type.into(),
            source_id: source_id.to_string(),
            date: date.format("%Y-%m-%d").to_string(),
        })
        .await
        .map_err(|status| Peer::Accounting.failed(&status))?
        .into_inner();
    Ok(match reply.outcome() {
        JournalReversalOutcome::Reversed => ReversalOutcome::Reversed,
        JournalReversalOutcome::PeriodClosed => ReversalOutcome::PeriodClosed,
        JournalReversalOutcome::NotFound => ReversalOutcome::NotFound,
        JournalReversalOutcome::Unspecified => {
            return Err(Peer::Accounting.malformed("reversal outcome unspecified"));
        }
    })
}
