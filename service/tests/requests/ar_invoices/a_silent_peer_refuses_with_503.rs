use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{act::act, create::create, invoice_body::invoice_body};

#[tokio::test]
#[serial]
async fn a_silent_peer_refuses_with_503() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let inv = create(&request, &token, invoice_body()).await;
        let posted = create(&request, &token, invoice_body()).await;
        assert_eq!(act(&request, &token, &posted, "confirm").await.0, 200);
        let path = format!("/v1/ar/invoices/{}", inv["id"].as_str().unwrap());
        stubs.with(|s| s.peers_down = true);

        let (status, resp) = call(
            &request,
            "POST",
            "/v1/ar/invoices",
            &token,
            Some(invoice_body()),
            None,
        )
        .await;
        assert_eq!(status, 503, "{resp}");
        let change = json!({"customer_id": Fixture::Customer.id()});
        assert_eq!(
            call(&request, "PATCH", &path, &token, Some(change), None)
                .await
                .0,
            503
        );
        assert_eq!(act(&request, &token, &inv, "confirm").await.0, 503);
        assert_eq!(act(&request, &token, &posted, "void").await.0, 503);

        // Nothing changed, and what needs no peer still works.
        let (_, list) = call(&request, "GET", "/v1/ar/invoices", &token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 2);
        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            &token,
            Some(json!({"notes": "x"})),
            None,
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        let posted_path = format!("/v1/ar/invoices/{}", posted["id"].as_str().unwrap());
        let (_, got) = call(&request, "GET", &posted_path, &token, None, None).await;
        assert_eq!(got["data"]["status"], "posted");
    })
    .await;
}
