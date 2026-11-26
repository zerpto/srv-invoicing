use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{act::act, create::create, invoice_body::invoice_body};

#[tokio::test]
#[serial]
async fn update_changes_a_draft_only() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let inv = create(&request, &token, invoice_body()).await;
        let path = format!("/v1/ar/invoices/{}", inv["id"].as_str().unwrap());

        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            &token,
            Some(json!({
                "notes": null,
                "invoice_date": "2026-10-19",
                "lines": [{"description": "Jasa", "quantity": "1", "unit_price": "100000", "account_id": Fixture::RevenueAccount.id()}],
            })),
            None,
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        let changed = &resp["data"];
        assert_eq!(changed["notes"], Value::Null);
        assert_eq!(changed["invoice_date"], "2026-10-19");
        // Without a new due date, the one the terms gave stays.
        assert_eq!(changed["due_date"], "2026-11-17");
        assert_eq!(changed["total"], "100000.00");
        assert_eq!(changed["amount_due"], "100000.00");
        assert_eq!(changed["lines"].as_array().unwrap().len(), 1);
        assert_eq!(changed["number"], inv["number"]);

        // An empty list leaves no lines, and such an invoice cannot be posted.
        let (status, resp) = call(&request, "PATCH", &path, &token, Some(json!({"lines": []})), None).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["total"], "0.00");
        assert_eq!(act(&request, &token, &inv, "confirm").await.0, 422);

        let (status, _) = call(&request, "PATCH", &path, &token, Some(json!({"currency": "USD"})), None).await;
        assert_eq!(status, 422);
        let (status, _) = call(&request, "PATCH", &path, &token, Some(json!({"customer_id": Fixture::ArchivedCustomer.id()})), None).await;
        assert_eq!(status, 422);

        // Once posted, it can no longer be edited.
        let posted = create(&request, &token, invoice_body()).await;
        assert_eq!(act(&request, &token, &posted, "confirm").await.0, 200);
        let posted_path = format!("/v1/ar/invoices/{}", posted["id"].as_str().unwrap());
        let (status, _) = call(&request, "PATCH", &posted_path, &token, Some(json!({"notes": "x"})), None).await;
        assert_eq!(status, 409);
    })
    .await;
}
