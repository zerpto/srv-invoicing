use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{create::create, invoice_body::invoice_body};

#[tokio::test]
#[serial]
async fn permissions_and_tenant_isolation() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let owner = token_for(&ctx, Fixture::Owner, Some(tenant));
        let inv = create(&request, &owner, invoice_body()).await;
        let path = format!("/v1/ar/invoices/{}", inv["id"].as_str().unwrap());

        let reader = token_for(&ctx, Fixture::Reader, Some(tenant));
        assert_eq!(
            call(&request, "GET", "/v1/ar/invoices", &reader, None, None)
                .await
                .0,
            200
        );
        assert_eq!(
            call(&request, "GET", &path, &reader, None, None).await.0,
            200
        );
        assert_eq!(
            call(
                &request,
                "POST",
                "/v1/ar/invoices",
                &reader,
                Some(invoice_body()),
                None
            )
            .await
            .0,
            403
        );
        assert_eq!(
            call(
                &request,
                "PATCH",
                &path,
                &reader,
                Some(json!({"notes": "x"})),
                None
            )
            .await
            .0,
            403
        );
        assert_eq!(
            call(
                &request,
                "POST",
                &format!("{path}/confirm"),
                &reader,
                None,
                None
            )
            .await
            .0,
            403
        );
        assert_eq!(
            call(
                &request,
                "POST",
                &format!("{path}/void"),
                &reader,
                None,
                None
            )
            .await
            .0,
            403
        );

        let outsider = token_for(&ctx, Fixture::Outsider, Some(tenant));
        assert_eq!(
            call(&request, "GET", "/v1/ar/invoices", &outsider, None, None)
                .await
                .0,
            403
        );

        let no_tenant = token_for(&ctx, Fixture::Owner, None);
        assert_eq!(
            call(&request, "GET", "/v1/ar/invoices", &no_tenant, None, None)
                .await
                .0,
            403
        );
        assert_eq!(
            call(&request, "GET", "/v1/ar/invoices", "nonsense", None, None)
                .await
                .0,
            401
        );

        let other = token_for(&ctx, Fixture::Owner, Some(Uuid::now_v7()));
        assert_eq!(
            call(&request, "GET", &path, &other, None, None).await.0,
            404
        );
        assert_eq!(
            call(
                &request,
                "PATCH",
                &path,
                &other,
                Some(json!({"notes": "x"})),
                None
            )
            .await
            .0,
            404
        );
        assert_eq!(
            call(
                &request,
                "POST",
                &format!("{path}/confirm"),
                &other,
                None,
                None
            )
            .await
            .0,
            404
        );
        let (_, list) = call(&request, "GET", "/v1/ar/invoices", &other, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 0);
        // Numbering is per tenant.
        assert_eq!(
            create(&request, &other, invoice_body()).await["number"],
            "INV-2026-00001"
        );
    })
    .await;
}
