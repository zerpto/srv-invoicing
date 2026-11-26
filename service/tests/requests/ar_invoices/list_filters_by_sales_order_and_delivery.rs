use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{create::create, invoice_body::invoice_body, invoice_order::invoice_order};

#[tokio::test]
#[serial]
async fn list_filters_by_sales_order_and_delivery() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        create(&request, &token, invoice_body()).await;
        let body = json!({"delivery_ids": [Fixture::SecondDelivery.id()]});
        let (status, sourced) = invoice_order(&request, &token, Fixture::SalesOrder, body).await;
        assert_eq!(status, 201, "{sourced}");
        let sourced = sourced["data"]["id"].clone();

        let ids = |resp: &Value| -> Vec<Value> {
            resp["data"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| i["id"].clone())
                .collect()
        };
        let list = |query: String, token: String| {
            let request = &request;
            async move {
                call(
                    request,
                    "GET",
                    &format!("/v1/ar/invoices?{query}"),
                    &token,
                    None,
                    None,
                )
                .await
            }
        };
        let order = format!("sales_order_id={}", Fixture::SalesOrder.id());
        let delivery = format!("delivery_id={}", Fixture::SecondDelivery.id());

        // Only the invoice with a line from them; the typed one has none.
        for query in [
            order.clone(),
            delivery.clone(),
            format!("{order}&{delivery}&status=draft"),
        ] {
            let (status, resp) = list(query.clone(), token.clone()).await;
            assert_eq!(status, 200, "{query}");
            assert_eq!(ids(&resp), vec![sourced.clone()], "{query}");
            assert_eq!(resp["meta"]["pagination"]["total_items"], 1, "{query}");
        }

        // Another delivery, another filter, and ids of the wrong kind or
        // shape match nothing.
        for query in [
            format!("delivery_id={}", Fixture::Delivery.id()),
            format!("{order}&status=posted"),
            format!("sales_order_id={}", Fixture::SecondDelivery.id()),
            "sales_order_id=so-nonsense".to_string(),
            "delivery_id=".to_string(),
        ] {
            let (status, resp) = list(query.clone(), token.clone()).await;
            assert_eq!(status, 200, "{query}");
            assert!(ids(&resp).is_empty(), "{query}: {resp}");
        }

        // Another tenant sees none of it.
        let other = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let (_, resp) = list(order, other).await;
        assert!(ids(&resp).is_empty(), "{resp}");
    })
    .await;
}
