use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{token_for, Fixture, Stubs};

use super::{act::act, create::create, receipt_line::receipt_bill};

#[tokio::test]
#[serial]
async fn confirm_applies_down_payments() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let mut body = receipt_bill(Fixture::ReceiptLine, "60", "52000");
        body["apply_down_payments"] = json!(true);
        let bill = create(&request, &token, body).await;
        assert_eq!(bill["apply_down_payments"], true);
        stubs.with(|s| s.down_payment = Some("1000000.00".to_string()));

        // The answer of accounting is lost first: the retry books nothing new.
        stubs.with(|s| s.lose_next_answer = true);
        assert_eq!(act(&request, &token, &bill, "confirm").await.0, 503);
        let (status, resp) = act(&request, &token, &bill, "confirm").await;
        assert_eq!(status, 200, "{resp}");
        let posted = &resp["data"];
        assert_eq!(posted["status"], "partially_paid");
        assert_eq!(posted["total"], "3120000.00");
        assert_eq!(posted["amount_due"], "2120000.00");
        assert_eq!(stubs.with(|s| s.entries.len()), 1);

        let requests = stubs.with(|s| s.down_payment_requests.clone());
        assert_eq!(requests.len(), 1);
        let asked = &requests[0];
        assert_eq!(
            asked.ap_invoice_id,
            bill["id"].as_str().unwrap().trim_start_matches("bil-")
        );
        assert_eq!(asked.vendor_id, Fixture::Vendor.wire());
        assert_eq!(
            asked.purchase_order_ids,
            vec![Fixture::PurchaseOrder.wire()]
        );
        assert_eq!(asked.amount, "3120000.00");
        assert_eq!(asked.date, "2026-10-19");

        // Paid in part, it can no longer be voided.
        assert_eq!(act(&request, &token, &bill, "void").await.0, 409);
    })
    .await;
}
