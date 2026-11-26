use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;
use zerpto_proto::accounting::v1::JournalSourceType;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{act::act, bill_body::bill_body, create::create, receipt_line::receipt_bill};

#[tokio::test]
#[serial]
async fn confirm_books_and_void_frees_the_receipt() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let bill = create(&request, &token, bill_body()).await;
        let uuid = bill["id"]
            .as_str()
            .unwrap()
            .trim_start_matches("bil-")
            .to_string();

        let (status, resp) = act(&request, &token, &bill, "confirm").await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["status"], "posted");
        assert_eq!(resp["data"]["amount_due"], "15500001.00");
        assert!(resp["data"]["journal_entry_id"]
            .as_str()
            .unwrap()
            .starts_with("jen-"));
        let (_, entry) = stubs
            .with(|s| s.entries.get(&uuid).cloned())
            .expect("an entry");
        assert_eq!(entry.source_type(), JournalSourceType::ApInvoice);
        assert_eq!(
            entry.description,
            format!("Vendor bill {}", bill["number"].as_str().unwrap())
        );
        // Both lines are on the expense account: one debit, then the payable.
        assert_eq!(entry.lines.len(), 2);
        assert_eq!(entry.lines[0].account_id, Fixture::ExpenseAccount.wire());
        assert_eq!(entry.lines[0].debit, "15500001.00");
        assert_eq!(entry.lines[1].account_id, Fixture::PayableAccount.wire());
        assert_eq!(entry.lines[1].credit, "15500001.00");
        // Down payments are applied only when asked for.
        assert!(stubs.with(|s| s.down_payment_requests.is_empty()));
        assert_eq!(act(&request, &token, &bill, "confirm").await.0, 409);

        // Voiding a bill frees its receipts for a new bill.
        let receipt = create(
            &request,
            &token,
            receipt_bill(Fixture::ReceiptLine, "60", "52000"),
        )
        .await;
        assert_eq!(act(&request, &token, &receipt, "confirm").await.0, 200);
        let (status, _) = call(
            &request,
            "POST",
            "/v1/ap/invoices",
            &token,
            Some(receipt_bill(Fixture::ReceiptLine, "60", "52000")),
            None,
        )
        .await;
        assert_eq!(status, 409);
        let (status, resp) = act(&request, &token, &receipt, "void").await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["status"], "void");
        assert_eq!(resp["data"]["amount_due"], "0.00");
        let again = create(
            &request,
            &token,
            receipt_bill(Fixture::ReceiptLine, "60", "52000"),
        )
        .await;
        assert_eq!(again["match_status"], "matched");
        assert_eq!(act(&request, &token, &receipt, "void").await.0, 409);

        // A draft is not voidable.
        assert_eq!(act(&request, &token, &again, "void").await.0, 409);
    })
    .await;
}
