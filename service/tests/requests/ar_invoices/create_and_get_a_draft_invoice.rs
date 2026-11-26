use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{create::create, invoice_body::invoice_body};

#[tokio::test]
#[serial]
async fn create_and_get_a_draft_invoice() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let (status, resp) = call(
            &request,
            "POST",
            "/v1/ar/invoices",
            &token,
            Some(invoice_body()),
            None,
        )
        .await;
        assert_eq!(status, 201, "{resp}");
        assert_eq!(resp["meta"], json!({}));
        let inv = &resp["data"];
        assert!(inv["id"].as_str().unwrap().starts_with("inv-"));
        assert_eq!(inv["number"], "INV-2026-00001");
        assert_eq!(inv["customer_id"], Fixture::Customer.id());
        assert_eq!(inv["status"], "draft");
        assert_eq!(inv["invoice_date"], "2026-10-18");
        // The customer's 30 days.
        assert_eq!(inv["due_date"], "2026-11-17");
        assert_eq!(inv["currency"], "IDR");
        assert_eq!(inv["notes"], "Pembayaran ke rekening BCA");
        assert_eq!(inv["subtotal"], "2450001.00");
        assert_eq!(inv["tax_total"], "0.00");
        assert_eq!(inv["total"], "2450001.00");
        assert_eq!(inv["amount_due"], "2450001.00");
        assert_eq!(inv["journal_entry_id"], Value::Null);
        let line = &inv["lines"][0];
        assert!(line["id"].as_str().unwrap().starts_with("invl-"));
        assert_eq!(line["item_id"], Fixture::Item.id());
        assert_eq!(line["receipt_line_id"], Value::Null);
        assert_eq!(line["tax_rate_id"], Value::Null);
        // The account falls back to the item's sales account.
        assert_eq!(line["account_id"], Fixture::RevenueAccount.id());
        assert_eq!(line["quantity"], "30.00");
        assert_eq!(line["line_subtotal"], "1950000.00");
        assert_eq!(inv["lines"][1]["line_subtotal"], "500001.00");

        let path = format!("/v1/ar/invoices/{}", inv["id"].as_str().unwrap());
        let (status, got) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(got["data"], *inv);
        for bad in [
            "inv-00000000-0000-0000-0000-000000000000",
            "nonsense",
            "bil-0192f000-0000-7000-8000-000000000000",
        ] {
            let (status, _) = call(
                &request,
                "GET",
                &format!("/v1/ar/invoices/{bad}"),
                &token,
                None,
                None,
            )
            .await;
            assert_eq!(status, 404, "{bad}");
        }

        // A due date sent wins over the terms, and the number goes on.
        let mut body = invoice_body();
        body["due_date"] = json!("2026-10-20");
        let second = create(&request, &token, body).await;
        assert_eq!(second["number"], "INV-2026-00002");
        assert_eq!(second["due_date"], "2026-10-20");
    })
    .await;
}
