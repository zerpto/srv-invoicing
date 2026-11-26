use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{act::act, create::create, invoice_body::invoice_body};

/// Accounting books the entry but its answer is lost: the invoice stays a
/// locked draft, and posting it again finishes with the same entry.
#[tokio::test]
#[serial]
async fn confirm_is_safe_to_retry() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let inv = create(&request, &token, invoice_body()).await;
        let path = format!("/v1/ar/invoices/{}", inv["id"].as_str().unwrap());

        stubs.with(|s| s.lose_next_answer = true);
        let (status, resp) = act(&request, &token, &inv, "confirm").await;
        assert_eq!(status, 503, "{resp}");
        let (_, got) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(got["data"]["status"], "draft");

        // The draft can no longer change what it books.
        let (status, _) = call(
            &request,
            "PATCH",
            &path,
            &token,
            Some(json!({"notes": "x"})),
            None,
        )
        .await;
        assert_eq!(status, 409);

        let (status, resp) = act(&request, &token, &inv, "confirm").await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["status"], "posted");
        let entries = stubs.with(|s| s.entries.clone());
        assert_eq!(entries.len(), 1);
        let (entry_id, _) = entries.values().next().unwrap();
        assert_eq!(resp["data"]["journal_entry_id"], format!("jen-{entry_id}"));
    })
    .await;
}
