use loco_rs::testing::prelude::*;
use serde_json::Value;
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{bill_body::bill_body, create::create, receipt_line::receipt_bill};

#[tokio::test]
#[serial]
async fn list_filters_by_purchase_order_and_receipt() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        create(&request, &token, bill_body()).await;
        let sourced = create(
            &request,
            &token,
            receipt_bill(Fixture::ReceiptLine, "60", "52000"),
        )
        .await;

        let ids = |resp: &Value| -> Vec<Value> {
            resp["data"]
                .as_array()
                .unwrap()
                .iter()
                .map(|b| b["id"].clone())
                .collect()
        };
        let list = |query: String, token: String| {
            let request = &request;
            async move {
                call(
                    request,
                    "GET",
                    &format!("/v1/ap/invoices?{query}"),
                    &token,
                    None,
                    None,
                )
                .await
            }
        };
        let order = format!("purchase_order_id={}", Fixture::PurchaseOrder.id());
        let receipt = format!("goods_receipt_id={}", Fixture::GoodsReceipt.id());

        // Only the bill with a line from them; the typed one has none.
        for query in [
            order.clone(),
            receipt.clone(),
            format!("{order}&{receipt}&status=draft"),
        ] {
            let (status, resp) = list(query.clone(), token.clone()).await;
            assert_eq!(status, 200, "{query}");
            assert_eq!(ids(&resp), vec![sourced["id"].clone()], "{query}");
            assert_eq!(resp["meta"]["pagination"]["total_items"], 1, "{query}");
        }

        // Another filter, and ids of the wrong kind or shape match nothing.
        for query in [
            format!("{order}&status=posted"),
            format!("goods_receipt_id={}", Fixture::PurchaseOrder.id()),
            "purchase_order_id=po-nonsense".to_string(),
            "goods_receipt_id=".to_string(),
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
