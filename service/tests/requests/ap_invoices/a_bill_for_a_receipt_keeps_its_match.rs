use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{act::act, create::create, receipt_line::receipt_bill};

#[tokio::test]
#[serial]
async fn a_bill_for_a_receipt_keeps_its_match() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let bill = create(&request, &token, receipt_bill(Fixture::ReceiptLine, "60", "52000")).await;
        assert_eq!(bill["total"], "3120000.00");
        assert_eq!(bill["receipt_ids"], json!([Fixture::GoodsReceipt.id()]));
        assert_eq!(bill["match_status"], "matched");
        let line = &bill["lines"][0];
        assert_eq!(line["receipt_line_id"], Fixture::ReceiptLine.id());
        // No account and no item: the ordered line's account.
        assert_eq!(line["account_id"], Fixture::ExpenseAccount.id());

        // Another bill cannot cover the same receipt line.
        let (status, _) = call(&request, "POST", "/v1/ap/invoices", &token, Some(receipt_bill(Fixture::ReceiptLine, "1", "52000")), None).await;
        assert_eq!(status, 409);

        // Reading it asks no peer: the match is a snapshot.
        stubs.with(|s| s.peers_down = true);
        let path = format!("/v1/ap/invoices/{}", bill["id"].as_str().unwrap());
        let (status, got) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(got["data"], bill);
        stubs.with(|s| s.peers_down = false);

        // More than was received is over the match and cannot be posted; the
        // bill can be changed to match.
        let change = json!({"lines": [{"receipt_line_id": Fixture::ReceiptLine.id(), "description": "Kertas", "quantity": "61", "unit_price": "52000"}]});
        let (status, resp) = call(&request, "PATCH", &path, &token, Some(change), None).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["match_status"], "exceeds_tolerance");
        assert_eq!(act(&request, &token, &bill, "confirm").await.0, 422);
        let change = json!({"lines": [{"receipt_line_id": Fixture::ReceiptLine.id(), "description": "Kertas", "quantity": "60", "unit_price": "52001"}]});
        let (_, resp) = call(&request, "PATCH", &path, &token, Some(change), None).await;
        assert_eq!(resp["data"]["match_status"], "exceeds_tolerance");
        let change = json!({"lines": [{"receipt_line_id": Fixture::ReceiptLine.id(), "description": "Kertas", "quantity": "50", "unit_price": "52000"}]});
        let (_, resp) = call(&request, "PATCH", &path, &token, Some(change), None).await;
        assert_eq!(resp["data"]["match_status"], "matched");

        // A vendor the receipt's order is not for is refused, also when only
        // the vendor changes.
        let (status, _) = call(&request, "PATCH", &path, &token, Some(json!({"vendor_id": Fixture::OtherVendor.id()})), None).await;
        assert_eq!(status, 422);

        assert_eq!(act(&request, &token, &bill, "confirm").await.0, 200);
    })
    .await;
}
