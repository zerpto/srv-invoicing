use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::bill_body::bill_body;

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
            ("currency", json!("USD"), 422),
            ("vendor_id", json!(Fixture::Customer.id()), 422),
            (
                "vendor_id",
                json!("vnd-0192f000-0000-7000-8000-0000000000ff"),
                422,
            ),
            (
                "document_id",
                json!("doc-0192f000-0000-7000-8000-0000000000ff"),
                422,
            ),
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
            ("lines", json!([line(json!({}))]), 422),
            (
                "lines",
                json!([line(json!({"receipt_line_id": "grl-nonsense"}))]),
                422,
            ),
            (
                "lines",
                json!([line(
                    json!({"receipt_line_id": "grl-0192f000-0000-7000-8000-0000000000ff"})
                )]),
                422,
            ),
            (
                "lines",
                json!([line(
                    json!({"receipt_line_id": Fixture::DraftReceiptLine.id()})
                )]),
                409,
            ),
            (
                "lines",
                json!([line(
                    json!({"receipt_line_id": Fixture::OtherVendorReceiptLine.id()})
                )]),
                422,
            ),
            (
                "lines",
                json!([
                    line(json!({"receipt_line_id": Fixture::ReceiptLine.id()})),
                    line(json!({"receipt_line_id": Fixture::ReceiptLine.id()})),
                ]),
                409,
            ),
        ];
        for (field, value, expected) in cases {
            let mut body = bill_body();
            body[field] = value.clone();
            let (status, resp) = call(
                &request,
                "POST",
                "/v1/ap/invoices",
                &token,
                Some(body),
                None,
            )
            .await;
            assert_eq!(status, expected, "{field} = {value}: {resp}");
        }
        let (_, list) = call(&request, "GET", "/v1/ap/invoices", &token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 0);
    })
    .await;
}
