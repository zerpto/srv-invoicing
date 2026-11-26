use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{call, token_for, Fixture, Stubs};

use super::{
    current::{current, wire_id},
    deliver::deliver,
    due_events::due_events,
    vendor_event::vendor_event,
};

#[tokio::test]
#[serial]
async fn a_down_payment_is_counted_once() {
    request::<App, _, _>(|request, ctx| async move {
        let stubs = Stubs::start().await;
        stubs.with(|s| s.down_payment = Some("1000000.00".to_string()));
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let body = |line: Fixture| {
            json!({
                "vendor_id": Fixture::Vendor.id(),
                "invoice_date": "2026-10-19",
                "currency": "IDR",
                "apply_down_payments": true,
                "lines": [{"receipt_line_id": line.id(), "description": "Kertas A4", "quantity": "60", "unit_price": "52000"}],
            })
        };
        let (status, resp) =
            call(&request, "POST", "/v1/ap/invoices", &token, Some(body(Fixture::ReceiptLine)), None).await;
        assert_eq!(status, 201, "{resp}");
        let bill: Value = resp["data"].clone();
        let id = wire_id(&bill);
        let confirm = format!("/v1/ap/invoices/{}/confirm", bill["id"].as_str().unwrap());
        let (status, resp) = call(&request, "POST", &confirm, &token, None, None).await;
        assert_eq!(status, 200, "{resp}");
        let applied = ("partially_paid".to_string(), "2120000.00".to_string());
        assert_eq!(current(&request, &token, &bill).await, applied);

        // Payment's event for what the reply already said.
        let payment = Uuid::now_v7();
        let mut down = vendor_event(tenant, payment, Uuid::now_v7(), &id, "1000000.00");
        down["cause"] = json!("down_payment");
        deliver(&ctx, "vendor_payment.allocated", tenant, &down).await;
        assert_eq!(current(&request, &token, &bill).await, applied);
        assert!(due_events(&ctx.db, "ap", &id).await.is_empty());

        // Taken back, the bill owes it again.
        deliver(&ctx, "vendor_payment.allocation_removed", tenant, &down).await;
        deliver(&ctx, "vendor_payment.allocation_removed", tenant, &down).await;
        assert_eq!(
            current(&request, &token, &bill).await,
            ("posted".to_string(), "3120000.00".to_string())
        );
        let events = due_events(&ctx.db, "ap", &id).await;
        assert_eq!(events.len(), 1);
        assert_eq!(events[0]["cause"], "payment_allocation_removed");
        assert_eq!(events[0]["amount"], "1000000.00");
    })
    .await;
}
