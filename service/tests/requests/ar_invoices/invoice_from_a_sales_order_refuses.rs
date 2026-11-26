use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::invoice_order::invoice_order;

#[tokio::test]
#[serial]
async fn invoice_from_a_sales_order_refuses() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));

        // An order the tenant does not have, or an id that is not an order's.
        let unknown = format!("/v1/sales/orders/so-{}/invoice", Uuid::now_v7());
        assert_eq!(
            call(&request, "POST", &unknown, &token, Some(json!({})), None)
                .await
                .0,
            404
        );
        let wrong = format!("/v1/sales/orders/{}/invoice", Fixture::Customer.id());
        assert_eq!(
            call(&request, "POST", &wrong, &token, Some(json!({})), None)
                .await
                .0,
            404
        );

        // order_not_invoiceable
        assert_eq!(
            invoice_order(&request, &token, Fixture::DraftSalesOrder, json!({}))
                .await
                .0,
            409
        );
        assert_eq!(
            invoice_order(&request, &token, Fixture::CancelledSalesOrder, json!({}))
                .await
                .0,
            409
        );
        // nothing_to_invoice
        assert_eq!(
            invoice_order(&request, &token, Fixture::EmptySalesOrder, json!({}))
                .await
                .0,
            422
        );
        // unknown_delivery: another order's, a missing one, or not a dn- id.
        let ids = |ids: Vec<String>| json!({"delivery_ids": ids});
        assert_eq!(
            invoice_order(
                &request,
                &token,
                Fixture::SalesOrder,
                ids(vec![Fixture::OtherOrderDelivery.id()])
            )
            .await
            .0,
            422
        );
        assert_eq!(
            invoice_order(
                &request,
                &token,
                Fixture::SalesOrder,
                ids(vec![format!("dn-{}", Uuid::now_v7())])
            )
            .await
            .0,
            422
        );
        assert_eq!(
            invoice_order(
                &request,
                &token,
                Fixture::SalesOrder,
                ids(vec![Fixture::Delivery.id(), "x".to_string()])
            )
            .await
            .0,
            422
        );
        // delivery_not_posted
        assert_eq!(
            invoice_order(
                &request,
                &token,
                Fixture::SalesOrder,
                ids(vec![Fixture::DraftDelivery.id()])
            )
            .await
            .0,
            422
        );
        // unknown_customer, customer_archived, currency_mismatch
        assert_eq!(
            invoice_order(&request, &token, Fixture::UnknownCustomerOrder, json!({}))
                .await
                .0,
            422
        );
        assert_eq!(
            invoice_order(&request, &token, Fixture::ArchivedCustomerOrder, json!({}))
                .await
                .0,
            422
        );
        assert_eq!(
            invoice_order(&request, &token, Fixture::UsdSalesOrder, json!({}))
                .await
                .0,
            422
        );
        // A malformed date, too many deliveries.
        assert_eq!(
            invoice_order(
                &request,
                &token,
                Fixture::SalesOrder,
                json!({"invoice_date": "18-10-2026"})
            )
            .await
            .0,
            422
        );
        let many: Vec<String> = (0..101).map(|_| format!("dn-{}", Uuid::now_v7())).collect();
        assert_eq!(
            invoice_order(&request, &token, Fixture::SalesOrder, ids(many))
                .await
                .0,
            422
        );

        // Only `ar.manage` may.
        let reader = token_for(&ctx, Fixture::Reader, Some(tenant));
        assert_eq!(
            invoice_order(&request, &reader, Fixture::SalesOrder, json!({}))
                .await
                .0,
            403
        );

        // dependency_unavailable: order or fulfillment cannot answer.
        stubs.with(|s| s.peers_down = true);
        assert_eq!(
            invoice_order(&request, &token, Fixture::SalesOrder, json!({}))
                .await
                .0,
            503
        );
        stubs.with(|s| s.peers_down = false);

        // None of it made an invoice.
        let (_, list) = call(&request, "GET", "/v1/ar/invoices", &token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 0);
    })
    .await;
}
