use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{create::create, invoice_body::invoice_body, invoice_order::invoice_order};

/// A line as the client sends it back, with its id.
fn sent(line: &Value) -> Value {
    json!({
        "id": line["id"],
        "item_id": line["item_id"],
        "description": line["description"],
        "quantity": line["quantity"],
        "unit_price": line["unit_price"],
        "account_id": line["account_id"],
    })
}

#[tokio::test]
#[serial]
async fn update_keeps_sourced_lines() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let body = json!({"delivery_ids": [Fixture::Delivery.id()]});
        let (status, resp) = invoice_order(&request, &token, Fixture::SalesOrder, body).await;
        assert_eq!(status, 201, "{resp}");
        let inv = resp["data"].clone();
        let path = format!("/v1/ar/invoices/{}", inv["id"].as_str().unwrap());
        let goods = inv["lines"][0].clone();
        let service = inv["lines"][1].clone();
        let patch = |lines: Vec<Value>| json!({ "lines": lines });

        // Kept by id: same id, same source; a lower quantity, a new price and
        // description are fine; a line without id is a new manual line.
        let mut lower = sent(&goods);
        lower["quantity"] = json!("25.00");
        lower["unit_price"] = json!("60000");
        lower["description"] = json!("Kertas A4 (diskon)");
        let manual = json!({"description": "Jasa pasang", "quantity": "1", "unit_price": "50000", "account_id": Fixture::RevenueAccount.id()});
        let (status, resp) = call(&request, "PATCH", &path, &token, Some(patch(vec![lower, sent(&service), manual])), None).await;
        assert_eq!(status, 200, "{resp}");
        let lines = resp["data"]["lines"].as_array().unwrap().clone();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0]["id"], goods["id"]);
        assert_eq!(lines[0]["quantity"], "25.00");
        assert_eq!(lines[0]["line_subtotal"], "1500000.00");
        for field in ["sales_order_id", "sales_order_line_id", "delivery_id", "delivery_line_id"] {
            assert_eq!(lines[0][field], goods[field], "{field}");
            assert_eq!(lines[1][field], service[field], "{field}");
            assert_eq!(lines[2][field], Value::Null, "{field}");
        }
        assert_eq!(lines[1]["id"], service["id"]);
        assert!(lines[2]["id"].as_str().unwrap().starts_with("invl-"));
        assert_eq!(resp["data"]["total"], "1700000.00");

        // Back up to the delivered quantity is allowed; above it is not.
        let mut back = sent(&lines[0]);
        back["quantity"] = json!("40");
        let (status, resp) = call(&request, "PATCH", &path, &token, Some(patch(vec![back.clone(), sent(&lines[1])])), None).await;
        assert_eq!(status, 200, "{resp}");
        let mut above = back.clone();
        above["quantity"] = json!("40.01");
        assert_eq!(call(&request, "PATCH", &path, &token, Some(patch(vec![above])), None).await.0, 422);

        // The item of a sourced line cannot change, nor be dropped or added.
        let mut other_item = back.clone();
        other_item["item_id"] = json!(Fixture::BareItem.id());
        assert_eq!(call(&request, "PATCH", &path, &token, Some(patch(vec![other_item])), None).await.0, 422);
        let mut no_item = back.clone();
        no_item["item_id"] = Value::Null;
        no_item["account_id"] = json!(Fixture::RevenueAccount.id());
        assert_eq!(call(&request, "PATCH", &path, &token, Some(patch(vec![no_item])), None).await.0, 422);
        let mut with_item = sent(&lines[1]);
        with_item["item_id"] = json!(Fixture::Item.id());
        assert_eq!(call(&request, "PATCH", &path, &token, Some(patch(vec![with_item])), None).await.0, 422);

        // unknown_invoice_line: a made-up id, another invoice's line, a line
        // sent twice, a malformed id.
        let mut made_up = back.clone();
        made_up["id"] = json!(format!("invl-{}", Uuid::now_v7()));
        assert_eq!(call(&request, "PATCH", &path, &token, Some(patch(vec![made_up])), None).await.0, 422);
        let other = create(&request, &token, invoice_body()).await;
        let foreign = sent(&other["lines"][0]);
        assert_eq!(call(&request, "PATCH", &path, &token, Some(patch(vec![foreign])), None).await.0, 422);
        assert_eq!(call(&request, "PATCH", &path, &token, Some(patch(vec![back.clone(), back.clone()])), None).await.0, 422);
        let mut malformed = back.clone();
        malformed["id"] = json!("x");
        assert_eq!(call(&request, "PATCH", &path, &token, Some(patch(vec![malformed])), None).await.0, 422);

        // None of the refusals changed it, and a change without lines keeps
        // them.
        let (status, resp) = call(&request, "PATCH", &path, &token, Some(json!({"notes": "Terima kasih"})), None).await;
        assert_eq!(status, 200, "{resp}");
        let lines = resp["data"]["lines"].as_array().unwrap();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0]["quantity"], "40.00");
        assert_eq!(lines[0]["delivery_line_id"], Fixture::DeliveryLine.id());

        // A manual invoice's lines can be kept by id too.
        let other_path = format!("/v1/ar/invoices/{}", other["id"].as_str().unwrap());
        let mut kept = sent(&other["lines"][1]);
        kept["quantity"] = json!("3");
        let (status, resp) = call(&request, "PATCH", &other_path, &token, Some(patch(vec![kept])), None).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["lines"][0]["id"], other["lines"][1]["id"]);
        assert_eq!(resp["data"]["lines"][0]["delivery_line_id"], Value::Null);
    })
    .await;
}
