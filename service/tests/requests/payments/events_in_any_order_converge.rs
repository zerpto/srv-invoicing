use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_invoicing::app::App;

use crate::requests::support::{token_for, Fixture, Stubs};

use super::{
    current::{current, wire_id},
    deliver::deliver,
    due_events::due_events,
    posted::posted_bill,
    vendor_event::vendor_event,
};

#[tokio::test]
#[serial]
async fn events_in_any_order_converge() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let bill = posted_bill(&request, &token).await;
        let id = wire_id(&bill);
        let untouched = ("posted".to_string(), "15000000.00".to_string());
        let event = || vendor_event(tenant, Uuid::now_v7(), Uuid::now_v7(), &id, "5000000.00");

        // A void before the posting it reverses.
        let voided = event();
        deliver(&ctx, "vendor_payment.voided", tenant, &voided).await;
        deliver(&ctx, "vendor_payment.posted", tenant, &voided).await;
        assert_eq!(current(&request, &token, &bill).await, untouched);

        // A removal before the allocation it takes back.
        let removed = event();
        deliver(&ctx, "vendor_payment.allocation_removed", tenant, &removed).await;
        deliver(&ctx, "vendor_payment.allocated", tenant, &removed).await;
        assert_eq!(current(&request, &token, &bill).await, untouched);
        assert!(due_events(&ctx.db, "ap", &id).await.is_empty());

        // Another tenant's event and another vendor's change nothing.
        let mut stranger = event();
        stranger["vendor_id"] = Fixture::OtherVendor.wire().into();
        deliver(&ctx, "vendor_payment.posted", tenant, &stranger).await;
        let other = Uuid::now_v7();
        let elsewhere = vendor_event(other, Uuid::now_v7(), Uuid::now_v7(), &id, "5000000.00");
        deliver(&ctx, "vendor_payment.posted", other, &elsewhere).await;
        assert_eq!(current(&request, &token, &bill).await, untouched);
    })
    .await;
}
