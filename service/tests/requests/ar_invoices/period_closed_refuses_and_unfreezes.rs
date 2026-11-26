use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{act::act, create::create, invoice_body::invoice_body};

#[tokio::test]
#[serial]
async fn period_closed_refuses_and_unfreezes() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let inv = create(&request, &token, invoice_body()).await;
        let path = format!("/v1/ar/invoices/{}", inv["id"].as_str().unwrap());

        stubs.with(|s| s.period_closed = true);
        assert_eq!(act(&request, &token, &inv, "confirm").await.0, 422);
        // Nothing was booked, so the draft can be fixed.
        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            &token,
            Some(json!({"invoice_date": "2026-11-02"})),
            None,
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        assert!(stubs.with(|s| s.entries.is_empty()));

        stubs.with(|s| s.period_closed = false);
        assert_eq!(act(&request, &token, &inv, "confirm").await.0, 200);
        stubs.with(|s| s.period_closed = true);
        assert_eq!(act(&request, &token, &inv, "void").await.0, 422);
        let (_, got) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(got["data"]["status"], "posted");
    })
    .await;
}
