use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{act::act, invoice_order::invoice_order};

/// The body that keeps `lines` of an invoice as they are.
fn keep(lines: &[Value]) -> Value {
    let lines: Vec<Value> = lines
        .iter()
        .map(|line| {
            json!({
                "id": line["id"],
                "item_id": line["item_id"],
                "description": line["description"],
                "quantity": line["quantity"],
                "unit_price": line["unit_price"],
                "account_id": line["account_id"],
            })
        })
        .collect();
    json!({ "lines": lines })
}

#[tokio::test]
#[serial]
async fn a_delivery_line_is_invoiced_once() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let (status, resp) = invoice_order(&request, &token, Fixture::SalesOrder, json!({})).await;
        assert_eq!(status, 201, "{resp}");
        let first = resp["data"].clone();
        let path = format!("/v1/ar/invoices/{}", first["id"].as_str().unwrap());

        // A draft holds its delivery lines.
        let (status, resp) = invoice_order(&request, &token, Fixture::SalesOrder, json!({})).await;
        assert_eq!(status, 422, "{resp}");
        let only = |id: Fixture| json!({"delivery_ids": [id.id()]});
        let (status, resp) = invoice_order(
            &request,
            &token,
            Fixture::SalesOrder,
            only(Fixture::Delivery),
        )
        .await;
        assert_eq!(status, 409, "{resp}");

        // Lowering a quantity keeps the whole delivery line held.
        let mut lines = first["lines"].as_array().unwrap().clone();
        lines[2]["quantity"] = Value::String("5.00".to_string());
        let (status, resp) = call(&request, "PATCH", &path, &token, Some(keep(&lines)), None).await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(
            invoice_order(
                &request,
                &token,
                Fixture::SalesOrder,
                only(Fixture::SecondDelivery)
            )
            .await
            .0,
            409
        );

        // Leaving a line out frees its delivery line, and only that one.
        let kept: Vec<Value> = vec![lines[0].clone(), lines[2].clone()];
        let (status, resp) = call(&request, "PATCH", &path, &token, Some(keep(&kept)), None).await;
        assert_eq!(status, 200, "{resp}");
        let (status, resp) = invoice_order(&request, &token, Fixture::SalesOrder, json!({})).await;
        assert_eq!(status, 201, "{resp}");
        let second = resp["data"].clone();
        assert_eq!(second["lines"].as_array().unwrap().len(), 1);
        assert_eq!(
            second["lines"][0]["delivery_line_id"],
            Fixture::DeliveryServiceLine.id()
        );
        assert_eq!(second["total"], "150000.00");

        // Posting keeps them held; voiding frees them, and the voided
        // invoice keeps its source fields.
        assert_eq!(act(&request, &token, &first, "confirm").await.0, 200);
        assert_eq!(
            invoice_order(&request, &token, Fixture::SalesOrder, json!({}))
                .await
                .0,
            422
        );
        let (status, resp) = act(&request, &token, &first, "void").await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(
            resp["data"]["lines"][0]["delivery_line_id"],
            Fixture::DeliveryLine.id()
        );
        assert_eq!(
            resp["data"]["lines"][1]["delivery_line_id"],
            Fixture::SecondDeliveryLine.id()
        );

        let (status, resp) = invoice_order(&request, &token, Fixture::SalesOrder, json!({})).await;
        assert_eq!(status, 201, "{resp}");
        let third = &resp["data"];
        let held: Vec<&Value> = third["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|line| &line["delivery_line_id"])
            .collect();
        assert_eq!(
            held,
            vec![
                &Value::String(Fixture::DeliveryLine.id()),
                &Value::String(Fixture::SecondDeliveryLine.id())
            ]
        );
        // The full delivered quantity again, not what the voided line billed.
        assert_eq!(third["lines"][1]["quantity"], "20.00");
    })
    .await;
}
