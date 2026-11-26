use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::invoice_body::invoice_body;

#[tokio::test]
#[serial]
async fn create_validates_the_input() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let line = |extra: serde_json::Value| {
            let mut line = json!({"description": "x", "quantity": "1", "unit_price": "10"});
            for (k, v) in extra.as_object().unwrap() {
                line[k] = v.clone();
            }
            line
        };
        let cases = [
            ("lines", json!([]), 422),
            ("invoice_date", json!("2026-02-30"), 422),
            ("currency", json!("RUPIAH"), 422),
            ("currency", json!("USD"), 422),
            ("customer_id", json!("cus-nonsense"), 422),
            ("customer_id", json!(Fixture::Vendor.id()), 422),
            ("customer_id", json!(Fixture::ArchivedCustomer.id()), 422),
            ("lines", json!([line(json!({"quantity": "0"}))]), 422),
            ("lines", json!([line(json!({"description": " "}))]), 422),
            ("lines", json!([line(json!({"unit_price": "1.234"}))]), 422),
            (
                "lines",
                json!([line(
                    json!({"tax_rate_id": "tax-0192f3a8-6e1b-7d27-a3c4-8b5f0d2e9a41"})
                )]),
                422,
            ),
            (
                "lines",
                json!([line(json!({"item_id": Fixture::ArchivedItem.id()}))]),
                422,
            ),
            (
                "lines",
                json!([line(json!({"account_id": Fixture::HeaderAccount.id()}))]),
                422,
            ),
            // No account, and an item without one.
            (
                "lines",
                json!([line(json!({"item_id": Fixture::BareItem.id()}))]),
                422,
            ),
            ("lines", json!([line(json!({}))]), 422),
        ];
        for (field, value, expected) in cases {
            let mut body = invoice_body();
            body[field] = value.clone();
            let (status, resp) = call(
                &request,
                "POST",
                "/v1/ar/invoices",
                &token,
                Some(body),
                None,
            )
            .await;
            assert_eq!(status, expected, "{field} = {value}: {resp}");
            assert!(resp["error"]["message"].is_string(), "{resp}");
            assert!(resp["error"].get("code").is_none(), "{resp}");
        }

        let (_, list) = call(&request, "GET", "/v1/ar/invoices", &token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 0);
    })
    .await;
}
