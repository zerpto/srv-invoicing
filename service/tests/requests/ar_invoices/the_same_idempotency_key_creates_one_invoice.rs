use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::invoice_body::invoice_body;

#[tokio::test]
#[serial]
async fn the_same_idempotency_key_creates_one_invoice() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let key = Some("ar-invoice-key-1");
        let (status, first) = call(
            &request,
            "POST",
            "/v1/ar/invoices",
            &token,
            Some(invoice_body()),
            key,
        )
        .await;
        assert_eq!(status, 201, "{first}");
        let (status, again) = call(
            &request,
            "POST",
            "/v1/ar/invoices",
            &token,
            Some(invoice_body()),
            key,
        )
        .await;
        assert_eq!(status, 201, "{again}");
        assert_eq!(again["data"]["id"], first["data"]["id"]);

        let path = format!(
            "/v1/ar/invoices/{}/confirm",
            first["data"]["id"].as_str().unwrap()
        );
        let (status, posted) = call(&request, "POST", &path, &token, None, Some("confirm-1")).await;
        assert_eq!(status, 200, "{posted}");
        let (status, replay) = call(&request, "POST", &path, &token, None, Some("confirm-1")).await;
        assert_eq!(status, 200, "{replay}");
        assert_eq!(replay["data"], posted["data"]);

        let (_, list) = call(&request, "GET", "/v1/ar/invoices", &token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 1);
    })
    .await;
}
