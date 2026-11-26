use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{bill_body::bill_body, create::create};

#[tokio::test]
#[serial]
async fn create_and_get_a_draft_bill() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let (status, resp) = call(
            &request,
            "POST",
            "/v1/ap/invoices",
            &token,
            Some(bill_body()),
            None,
        )
        .await;
        assert_eq!(status, 201, "{resp}");
        let bill = &resp["data"];
        assert!(bill["id"].as_str().unwrap().starts_with("bil-"));
        assert_eq!(bill["number"], "AP-2026-00001");
        assert_eq!(bill["vendor_id"], Fixture::Vendor.id());
        assert_eq!(bill["vendor_invoice_number"], "KW/2026/11/044");
        assert_eq!(bill["status"], "draft");
        // The vendor's 14 days.
        assert_eq!(bill["due_date"], "2026-11-15");
        assert_eq!(bill["subtotal"], "15500001.00");
        assert_eq!(bill["total"], "15500001.00");
        assert_eq!(bill["amount_due"], "15500001.00");
        assert_eq!(bill["journal_entry_id"], Value::Null);
        assert_eq!(bill["receipt_ids"], json!([]));
        assert_eq!(bill["document_id"], Value::Null);
        assert_eq!(bill["apply_down_payments"], false);
        assert_eq!(bill["match_status"], "not_applicable");
        let line = &bill["lines"][1];
        assert!(line["id"].as_str().unwrap().starts_with("bll-"));
        // The account falls back to the item's purchase account.
        assert_eq!(line["account_id"], Fixture::ExpenseAccount.id());
        assert_eq!(line["receipt_line_id"], Value::Null);

        let path = format!("/v1/ap/invoices/{}", bill["id"].as_str().unwrap());
        let (status, got) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(status, 200);
        assert_eq!(got["data"], *bill);

        // An archived vendor can still be billed, as in the monolith.
        let mut body = bill_body();
        body["vendor_id"] = json!(Fixture::ArchivedVendor.id());
        let second = create(&request, &token, body).await;
        assert_eq!(second["number"], "AP-2026-00002");
    })
    .await;
}
