use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{act::act, bill_body::bill_body, create::create};

#[tokio::test]
#[serial]
async fn update_changes_a_draft_only() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let bill = create(&request, &token, bill_body()).await;
        let path = format!("/v1/ap/invoices/{}", bill["id"].as_str().unwrap());

        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            &token,
            Some(json!({
                "vendor_invoice_number": null,
                "notes": null,
                "due_date": "2026-11-30",
                "apply_down_payments": true,
                "vendor_id": Fixture::OtherVendor.id(),
            })),
            None,
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        let changed = &resp["data"];
        assert_eq!(changed["vendor_invoice_number"], Value::Null);
        assert_eq!(changed["notes"], Value::Null);
        assert_eq!(changed["due_date"], "2026-11-30");
        assert_eq!(changed["apply_down_payments"], true);
        assert_eq!(changed["vendor_id"], Fixture::OtherVendor.id());
        // The stored lines were checked again and kept.
        assert_eq!(changed["total"], "15500001.00");
        assert_eq!(
            changed["lines"][1]["account_id"],
            Fixture::ExpenseAccount.id()
        );

        // A bill needs a line; a file must exist.
        assert_eq!(
            call(
                &request,
                "PATCH",
                &path,
                &token,
                Some(json!({"lines": []})),
                None
            )
            .await
            .0,
            422
        );
        let unknown_file = json!({"document_id": "doc-0192f000-0000-7000-8000-0000000000ff"});
        assert_eq!(
            call(&request, "PATCH", &path, &token, Some(unknown_file), None)
                .await
                .0,
            422
        );
        assert_eq!(
            call(
                &request,
                "PATCH",
                &path,
                &token,
                Some(json!({"currency": "USD"})),
                None
            )
            .await
            .0,
            422
        );

        assert_eq!(act(&request, &token, &bill, "confirm").await.0, 200);
        assert_eq!(
            call(
                &request,
                "PATCH",
                &path,
                &token,
                Some(json!({"notes": "x"})),
                None
            )
            .await
            .0,
            409
        );
    })
    .await;
}
