use std::collections::HashSet;

use sea_orm::prelude::Decimal;
use tonic::{Request, Response, Status};
use uuid::Uuid;
use zerpto_proto::accounting::v1::{
    accounts_server::Accounts, journal_entries_server::JournalEntries, Account,
    BatchGetAccountsRequest, BatchGetAccountsResponse, ControlAccount, ControlAccountRole,
    GetControlAccountsRequest, GetControlAccountsResponse, JournalPostingOutcome,
    JournalReversalOutcome, PostJournalEntryRequest, PostJournalEntryResponse,
    ReverseJournalEntryRequest, ReverseJournalEntryResponse,
};

use super::{stub::Stub, Fixture};

/// The accounts the chart has, and whether each accepts postings.
const CHART: [(Fixture, bool); 5] = [
    (Fixture::ExpenseAccount, true),
    (Fixture::RevenueAccount, true),
    (Fixture::HeaderAccount, false),
    (Fixture::ReceivableAccount, true),
    (Fixture::PayableAccount, true),
];

#[tonic::async_trait]
impl Accounts for Stub {
    async fn batch_get_accounts(
        &self,
        request: Request<BatchGetAccountsRequest>,
    ) -> Result<Response<BatchGetAccountsResponse>, Status> {
        self.peer()?;
        let ids = request.into_inner().account_ids;
        let accounts = CHART
            .into_iter()
            .filter(|(account, _)| ids.contains(&account.wire()))
            .map(|(account, accepts_postings)| Account {
                account_id: account.wire(),
                accepts_postings,
                code: account.wire()[..4].to_string(),
                name: format!("Account {}", &account.wire()[..8]),
            })
            .collect();
        Ok(Response::new(BatchGetAccountsResponse { accounts }))
    }

    async fn get_control_accounts(
        &self,
        request: Request<GetControlAccountsRequest>,
    ) -> Result<Response<GetControlAccountsResponse>, Status> {
        self.peer()?;
        let missing = self.0.lock().unwrap().control_accounts_missing;
        let control_accounts = request
            .into_inner()
            .roles()
            .map(|role| {
                let account = match role {
                    ControlAccountRole::AccountsReceivable => Some(Fixture::ReceivableAccount),
                    ControlAccountRole::AccountsPayable => Some(Fixture::PayableAccount),
                    _ => None,
                }
                .filter(|_| !missing);
                ControlAccount {
                    role: role.into(),
                    account_id: account.map(Fixture::wire),
                    accepts_postings: account.is_some(),
                }
            })
            .collect();
        Ok(Response::new(GetControlAccountsResponse {
            control_accounts,
        }))
    }
}

#[tonic::async_trait]
impl JournalEntries for Stub {
    async fn post_journal_entry(
        &self,
        request: Request<PostJournalEntryRequest>,
    ) -> Result<Response<PostJournalEntryResponse>, Status> {
        self.peer()?;
        let request = request.into_inner();
        let answer = |outcome: JournalPostingOutcome, id: Option<String>| {
            Ok(Response::new(PostJournalEntryResponse {
                outcome: outcome.into(),
                journal_entry_id: id,
                ..Default::default()
            }))
        };
        let mut state = self.0.lock().unwrap();
        if state.period_closed {
            return answer(JournalPostingOutcome::PeriodClosed, None);
        }
        let postable: HashSet<String> = CHART
            .into_iter()
            .filter(|(_, postable)| *postable)
            .map(|(account, _)| account.wire())
            .collect();
        if request
            .lines
            .iter()
            .any(|l| !postable.contains(&l.account_id))
        {
            return answer(JournalPostingOutcome::AccountNotPostable, None);
        }
        let amount = |text: &str| text.parse::<Decimal>().unwrap();
        let debit: Decimal = request.lines.iter().map(|l| amount(&l.debit)).sum();
        let credit: Decimal = request.lines.iter().map(|l| amount(&l.credit)).sum();
        if debit != credit {
            return Err(Status::invalid_argument("the entry does not balance"));
        }
        if let Some((id, booked)) = state.entries.get(&request.source_id) {
            if *booked != request {
                return answer(JournalPostingOutcome::SourceConflict, None);
            }
            return answer(JournalPostingOutcome::Posted, Some(id.clone()));
        }
        let id = Uuid::now_v7().to_string();
        state
            .entries
            .insert(request.source_id.clone(), (id.clone(), request));
        if state.lose_next_answer {
            state.lose_next_answer = false;
            return Err(Status::unavailable("the answer was lost"));
        }
        answer(JournalPostingOutcome::Posted, Some(id))
    }

    async fn reverse_journal_entry(
        &self,
        request: Request<ReverseJournalEntryRequest>,
    ) -> Result<Response<ReverseJournalEntryResponse>, Status> {
        self.peer()?;
        let request = request.into_inner();
        let mut state = self.0.lock().unwrap();
        let outcome = if state.period_closed {
            JournalReversalOutcome::PeriodClosed
        } else if !state.entries.contains_key(&request.source_id) {
            JournalReversalOutcome::NotFound
        } else {
            if !state.reversed.contains(&request.source_id) {
                state.reversed.push(request.source_id);
            }
            JournalReversalOutcome::Reversed
        };
        Ok(Response::new(ReverseJournalEntryResponse {
            outcome: outcome.into(),
            ..Default::default()
        }))
    }
}
