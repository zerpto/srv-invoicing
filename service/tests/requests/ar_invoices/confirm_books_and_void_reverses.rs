use loco_rs::testing::prelude::*;
use serde_json::Value;
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;
use zerpto_proto::accounting::v1::JournalSourceType;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{act::act, create::create, invoice_body::invoice_body};

#[tokio::test]
#[serial]
async fn confirm_books_and_void_reverses() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let mut body = invoice_body();
        // Two lines on the same account make one credit.
        body["lines"][0]["account_id"] = Value::String(Fixture::RevenueAccount.id());
        let inv = create(&request, &token, body).await;
        let uuid = inv["id"]
            .as_str()
            .unwrap()
            .trim_start_matches("inv-")
            .to_string();

        let (status, resp) = act(&request, &token, &inv, "confirm").await;
        assert_eq!(status, 200, "{resp}");
        let posted = &resp["data"];
        assert_eq!(posted["status"], "posted");
        assert_eq!(posted["amount_due"], "2450001.00");
        let entry_id = posted["journal_entry_id"].as_str().unwrap().to_string();
        assert!(entry_id.starts_with("jen-"));

        let (booked_id, entry) = stubs
            .with(|s| s.entries.get(&uuid).cloned())
            .expect("an entry");
        assert_eq!(format!("jen-{booked_id}"), entry_id);
        assert_eq!(entry.source_type(), JournalSourceType::ArInvoice);
        assert_eq!(entry.date, "2026-10-18");
        assert_eq!(entry.currency, "IDR");
        assert_eq!(
            entry.description,
            format!("Customer invoice {}", inv["number"].as_str().unwrap())
        );
        assert_eq!(entry.lines.len(), 2);
        assert_eq!(entry.lines[0].account_id, Fixture::ReceivableAccount.wire());
        assert_eq!(entry.lines[0].debit, "2450001.00");
        assert_eq!(entry.lines[0].credit, "0.00");
        assert_eq!(entry.lines[1].account_id, Fixture::RevenueAccount.wire());
        assert_eq!(entry.lines[1].credit, "2450001.00");

        // Posted once only.
        assert_eq!(act(&request, &token, &inv, "confirm").await.0, 409);

        let (status, resp) = act(&request, &token, &inv, "void").await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["status"], "void");
        assert_eq!(resp["data"]["amount_due"], "0.00");
        assert_eq!(resp["data"]["journal_entry_id"], entry_id);
        assert_eq!(stubs.with(|s| s.reversed.clone()), vec![uuid]);
        // Void is final.
        assert_eq!(act(&request, &token, &inv, "void").await.0, 409);
        assert_eq!(act(&request, &token, &inv, "confirm").await.0, 409);

        // A draft cannot be voided.
        let draft = create(&request, &token, invoice_body()).await;
        assert_eq!(act(&request, &token, &draft, "void").await.0, 409);

        // A missing receivable account refuses the posting.
        stubs.with(|s| s.control_accounts_missing = true);
        assert_eq!(act(&request, &token, &draft, "confirm").await.0, 422);
        let path = format!("/v1/ar/invoices/{}", draft["id"].as_str().unwrap());
        let (_, got) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(got["data"]["status"], "draft");
    })
    .await;
}
