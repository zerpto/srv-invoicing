use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{act::act, create::create, invoice_body::invoice_body};

#[tokio::test]
#[serial]
async fn list_filters_sorts_and_pages() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let token = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        let mut early = invoice_body();
        early["invoice_date"] = json!("2026-09-01");
        early["due_date"] = json!("2026-09-15");
        let early = create(&request, &token, early).await;
        let late = create(&request, &token, invoice_body()).await;
        assert_eq!(act(&request, &token, &late, "confirm").await.0, 200);

        let ids = |resp: &Value| -> Vec<Value> {
            resp["data"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| i["id"].clone())
                .collect()
        };
        let list = |query: &'static str| {
            let request = &request;
            let token = &token;
            async move {
                call(
                    request,
                    "GET",
                    &format!("/v1/ar/invoices{query}"),
                    token,
                    None,
                    None,
                )
                .await
            }
        };

        // Newest first by default.
        let (status, resp) = list("").await;
        assert_eq!(status, 200);
        assert_eq!(ids(&resp), vec![late["id"].clone(), early["id"].clone()]);
        assert_eq!(resp["meta"]["pagination"]["per_page"], 25);
        assert_eq!(
            ids(&list("?sort=invoice_date").await.1),
            vec![early["id"].clone(), late["id"].clone()]
        );
        assert_eq!(
            ids(&list("?sort=-due_date").await.1),
            vec![late["id"].clone(), early["id"].clone()]
        );
        assert_eq!(
            ids(&list("?sort=number").await.1),
            vec![early["id"].clone(), late["id"].clone()]
        );
        assert_eq!(
            ids(&list("?status=posted").await.1),
            vec![late["id"].clone()]
        );
        assert_eq!(
            ids(&list("?status=draft").await.1),
            vec![early["id"].clone()]
        );
        assert_eq!(
            ids(&list("?due_before=2026-09-15").await.1),
            vec![early["id"].clone()]
        );
        let by_customer = format!("?customer_id={}", Fixture::Customer.id());
        let (_, resp) = call(
            &request,
            "GET",
            &format!("/v1/ar/invoices{by_customer}"),
            &token,
            None,
            None,
        )
        .await;
        assert_eq!(resp["meta"]["pagination"]["total_items"], 2);
        assert_eq!(
            list("?customer_id=cus-nonsense").await.1["meta"]["pagination"]["total_items"],
            0
        );
        let (_, page) = list("?per_page=1&page=2").await;
        assert_eq!(ids(&page), vec![early["id"].clone()]);
        assert_eq!(page["meta"]["pagination"]["total_pages"], 2);

        for bad in [
            "?sort=total",
            "?status=open",
            "?due_before=soon",
            "?created_after=yesterday",
        ] {
            assert_eq!(list(bad).await.0, 400, "{bad}");
        }
    })
    .await;
}
