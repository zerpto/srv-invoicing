use loco_rs::testing::prelude::*;
use serial_test::serial;
use tonic::Request;
use uuid::Uuid;
use zerpto_invoicing::{app::App, grpc::VendorBillsService};
use zerpto_proto::invoicing::v1::{
    vendor_bills_server::VendorBills, BatchGetVendorBillsRequest, VendorBillStatus,
};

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
async fn payment_events_move_a_bill() {
    request::<App, _, _>(|request, ctx| async move {
        let _stubs = Stubs::start().await;
        let tenant = Uuid::now_v7();
        let token = token_for(&ctx, Fixture::Owner, Some(tenant));
        let bill = posted_bill(&request, &token).await;
        let id = wire_id(&bill);
        let state = |status: &str, due: &str| (status.to_string(), due.to_string());

        let payment = Uuid::now_v7();
        let (first, second) = (Uuid::now_v7(), Uuid::now_v7());
        let posted = vendor_event(tenant, payment, first, &id, "5000000.00");
        let allocated = vendor_event(tenant, payment, second, &id, "10000000.00");

        deliver(&ctx, "vendor_payment.posted", tenant, &posted).await;
        assert_eq!(
            current(&request, &token, &bill).await,
            state("partially_paid", "10000000.00")
        );
        deliver(&ctx, "vendor_payment.allocated", tenant, &allocated).await;
        assert_eq!(
            current(&request, &token, &bill).await,
            state("paid", "0.00")
        );

        let found = VendorBillsService::new(ctx.clone())
            .batch_get_vendor_bills(Request::new(BatchGetVendorBillsRequest {
                tenant_id: tenant.to_string(),
                bill_ids: vec![id.clone()],
            }))
            .await
            .unwrap()
            .into_inner()
            .bills;
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].vendor_id, Fixture::Vendor.wire());
        assert_eq!(found[0].status(), VendorBillStatus::Paid);
        assert_eq!(found[0].total, "15000000.00");
        assert_eq!(found[0].amount_due, "0.00");

        deliver(
            &ctx,
            "vendor_payment.allocation_removed",
            tenant,
            &allocated,
        )
        .await;
        assert_eq!(
            current(&request, &token, &bill).await,
            state("partially_paid", "10000000.00")
        );
        // The void names what the payment still had.
        deliver(&ctx, "vendor_payment.voided", tenant, &posted).await;
        assert_eq!(
            current(&request, &token, &bill).await,
            state("posted", "15000000.00")
        );

        // Everything again, late: nothing moves.
        deliver(&ctx, "vendor_payment.posted", tenant, &posted).await;
        deliver(&ctx, "vendor_payment.allocated", tenant, &allocated).await;
        deliver(
            &ctx,
            "vendor_payment.allocation_removed",
            tenant,
            &allocated,
        )
        .await;
        deliver(&ctx, "vendor_payment.voided", tenant, &posted).await;
        assert_eq!(
            current(&request, &token, &bill).await,
            state("posted", "15000000.00")
        );

        let causes: Vec<String> = due_events(&ctx.db, "ap", &id)
            .await
            .iter()
            .map(|data| data["cause"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(
            causes,
            [
                "payment_allocated",
                "payment_allocated",
                "payment_allocation_removed",
                "payment_voided",
            ]
        );
    })
    .await;
}
