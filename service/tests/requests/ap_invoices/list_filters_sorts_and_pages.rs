use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{act::act, bill_body::bill_body, create::create};

#[tokio::test]
#[serial]
async fn list_filters_sorts_and_pages() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let mut early = bill_body();
        early["invoice_date"] = json!("2026-09-01");
        early["vendor_id"] = json!(Fixture::OtherVendor.id());
        let early = create(&request, &token, early).await;
        let late = create(&request, &token, bill_body()).await;
        assert_eq!(act(&request, &token, &late, "confirm").await.0, 200);

        let get = |query: String| {
            let request = &request;
            let token = &token;
            async move {
                call(
                    request,
                    "GET",
                    &format!("/v1/ap/invoices{query}"),
                    token,
                    None,
                    None,
                )
                .await
            }
        };
        let ids = |resp: &Value| -> Vec<Value> {
            resp["data"]
                .as_array()
                .unwrap()
                .iter()
                .map(|b| b["id"].clone())
                .collect()
        };
        let (status, resp) = get(String::new()).await;
        assert_eq!(status, 200);
        assert_eq!(ids(&resp), vec![late["id"].clone(), early["id"].clone()]);
        assert_eq!(
            ids(&get("?sort=-invoice_date".into()).await.1),
            vec![late["id"].clone(), early["id"].clone()]
        );
        assert_eq!(
            ids(&get("?sort=due_date".into()).await.1),
            vec![early["id"].clone(), late["id"].clone()]
        );
        assert_eq!(
            ids(&get("?status=posted".into()).await.1),
            vec![late["id"].clone()]
        );
        assert_eq!(
            ids(&get(format!("?vendor_id={}", Fixture::OtherVendor.id()))
                .await
                .1),
            vec![early["id"].clone()]
        );
        assert_eq!(
            ids(&get("?due_before=2026-09-30".into()).await.1),
            vec![early["id"].clone()]
        );
        for bad in ["?sort=amount", "?status=paid_off", "?due_before=2026-13-01"] {
            assert_eq!(get(bad.to_string()).await.0, 400, "{bad}");
        }
    })
    .await;
}
