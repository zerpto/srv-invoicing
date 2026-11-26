use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use tonic::Request;
use uuid::Uuid;
use zerpto_invoicing::{app::App, grpc::CustomerInvoicesService};
use zerpto_proto::invoicing::v1::{
    customer_invoices_server::CustomerInvoices, BatchGetCustomerInvoicesRequest,
    CustomerInvoiceStatus, GetCustomerBalanceRequest,
};

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{
    current::{current, wire_id},
    deliver::deliver,
    due_events::due_events,
    posted::posted_invoice,
};

#[tokio::test]
#[serial]
async fn a_customer_payment_settles_the_invoice() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let invoice = posted_invoice(&request, &token).await;
        let id = wire_id(&invoice);
        let pay = |amount: &str, unallocated: &str| {
            json!({
                "tenant_id": tenant,
                "payment_id": Uuid::now_v7(),
                "customer_id": Fixture::Customer.wire(),
                "currency": "IDR",
                "allocations": [{"invoice_id": id, "amount": amount, "allocation_id": Uuid::now_v7()}],
                "unallocated_amount": unallocated,
            })
        };

        // Delivered twice, applied once.
        let first = pay("500000.00", "300000.00");
        deliver(&ctx, "customer_payment.posted", tenant, &first).await;
        deliver(&ctx, "customer_payment.posted", tenant, &first).await;
        assert_eq!(
            current(&request, &token, &invoice).await,
            ("partially_paid".to_string(), "1500000.00".to_string())
        );
        let events = due_events(&ctx.db, "ar", &id).await;
        assert_eq!(events.len(), 1);
        assert_eq!(events[0]["cause"], "payment_allocated");
        assert_eq!(events[0]["amount"], "500000.00");
        assert_eq!(events[0]["amount_due"], "1500000.00");
        assert_eq!(events[0]["status"], "partially_paid");
        assert_eq!(events[0]["payment_id"], first["payment_id"]);

        let service = CustomerInvoicesService::new(ctx.clone());
        let balance = service
            .get_customer_balance(Request::new(GetCustomerBalanceRequest {
                tenant_id: tenant.to_string(),
                customer_id: Fixture::Customer.wire(),
            }))
            .await
            .unwrap()
            .into_inner();
        assert_eq!(balance.unpaid_amount, "1500000.00");
        assert_eq!(balance.unapplied_amount, "300000.00");
        assert_eq!(balance.balance, "1200000.00");

        deliver(&ctx, "customer_payment.posted", tenant, &pay("1500000.00", "0.00")).await;
        assert_eq!(
            current(&request, &token, &invoice).await,
            ("paid".to_string(), "0.00".to_string())
        );

        let ask = |tenant: Uuid| BatchGetCustomerInvoicesRequest {
            tenant_id: tenant.to_string(),
            invoice_ids: vec![id.clone(), Uuid::now_v7().to_string()],
        };
        let found = service
            .batch_get_customer_invoices(Request::new(ask(tenant)))
            .await
            .unwrap()
            .into_inner()
            .invoices;
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].invoice_id, id);
        assert_eq!(found[0].customer_id, Fixture::Customer.wire());
        assert_eq!(found[0].status(), CustomerInvoiceStatus::Paid);
        assert_eq!(found[0].currency, "IDR");
        assert_eq!(found[0].total, "2000000.00");
        assert_eq!(found[0].amount_due, "0.00");
        assert_eq!(found[0].number, invoice["number"].as_str().unwrap());
        // Another tenant sees nothing of it.
        let other = service
            .batch_get_customer_invoices(Request::new(ask(Uuid::now_v7())))
            .await
            .unwrap()
            .into_inner();
        assert!(other.invoices.is_empty());

        let path = format!("/v1/ar/invoices/{}/void", invoice["id"].as_str().unwrap());
        assert_eq!(call(&request, "POST", &path, &token, None, None).await.0, 409);
    })
    .await;
}
