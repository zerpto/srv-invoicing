use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::{helpers::format_amount, http::problem::Problem};
use zerpto_proto::accounting::v1::{
    journal_entries_client::JournalEntriesClient, JournalLine as ProtoLine, JournalPostingOutcome,
    PostJournalEntryRequest,
};

use super::{JournalPosting, Peer, PeerClients, PostingOutcome};

/// Books `posting` in accounting and waits for the answer.
///
/// Accounting books a source at most once, so repeating the same posting is safe; when this fails
/// with `503`, whether it was booked is unknown and the caller must repeat the same posting to find
/// out.
///
/// # Errors
///
/// `503 dependency_unavailable`.
pub async fn post_journal_entry(
    ctx: &AppContext,
    posting: &JournalPosting,
) -> Result<PostingOutcome, Problem> {
    let mut client =
        JournalEntriesClient::new(PeerClients::require(ctx, Peer::Accounting)?.accounting);
    let reply = client
        .post_journal_entry(PostJournalEntryRequest {
            tenant_id: posting.tenant_id.to_string(),
            source_type: posting.source_type.into(),
            source_id: posting.source_id.to_string(),
            date: posting.date.format("%Y-%m-%d").to_string(),
            description: posting.description.clone(),
            currency: posting.currency.clone(),
            lines: posting
                .lines
                .iter()
                .map(|line| ProtoLine {
                    account_id: line.account_id.to_string(),
                    description: line.description.clone(),
                    debit: format_amount(&line.debit),
                    credit: format_amount(&line.credit),
                })
                .collect(),
        })
        .await
        .map_err(|status| Peer::Accounting.failed(&status))?
        .into_inner();
    Ok(match reply.outcome() {
        JournalPostingOutcome::Posted => {
            let id = reply
                .journal_entry_id
                .as_deref()
                .and_then(|id| Uuid::parse_str(id).ok())
                .ok_or_else(|| Peer::Accounting.malformed("posted without an entry id"))?;
            PostingOutcome::Posted(id)
        }
        JournalPostingOutcome::PeriodClosed => PostingOutcome::PeriodClosed,
        JournalPostingOutcome::UnknownAccount => PostingOutcome::UnknownAccount,
        JournalPostingOutcome::AccountNotPostable => PostingOutcome::AccountNotPostable,
        JournalPostingOutcome::CurrencyMismatch => PostingOutcome::CurrencyMismatch,
        JournalPostingOutcome::SourceConflict => {
            tracing::error!(source_id = %posting.source_id, "accounting holds another entry for this source");
            PostingOutcome::SourceConflict
        }
        JournalPostingOutcome::SourceReversed => {
            tracing::error!(source_id = %posting.source_id, "accounting reversed this source's entry already");
            PostingOutcome::SourceReversed
        }
        JournalPostingOutcome::Unspecified => {
            return Err(Peer::Accounting.malformed("posting outcome unspecified"));
        }
    })
}
