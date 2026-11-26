use std::time::Duration;

use loco_rs::testing::prelude::*;
use serial_test::serial;
use tonic::Code;
use uuid::Uuid;
use zerpto_invoicing::{app::App, grpc::server};
use zerpto_proto::invoicing::v1::{
    customer_invoices_client::CustomerInvoicesClient, vendor_bills_client::VendorBillsClient,
    BatchGetCustomerInvoicesRequest, BatchGetVendorBillsRequest,
};

/// Payment answers `503` when a service it asks is not registered
/// (`UNIMPLEMENTED`): ask the real server.
#[tokio::test]
#[serial]
async fn invoicing_is_served_over_grpc() {
    request::<App, _, _>(|_request, ctx| async move {
        let server = tokio::spawn(server::serve(ctx.clone()));
        // `settings.grpc.port` of `config/test.yaml`.
        let channel = zerpto_core::helpers::channel("http://127.0.0.1:5011").unwrap();
        let tenant_id = Uuid::now_v7().to_string();
        let mut invoices = CustomerInvoicesClient::new(channel.clone());
        let mut tries = 0;
        let found = loop {
            let answer = invoices
                .batch_get_customer_invoices(BatchGetCustomerInvoicesRequest {
                    tenant_id: tenant_id.clone(),
                    invoice_ids: vec![Uuid::now_v7().to_string()],
                })
                .await;
            match answer {
                Err(status) if status.code() == Code::Unavailable && tries < 50 => {
                    tries += 1;
                    tokio::time::sleep(Duration::from_millis(20)).await;
                }
                answer => break answer.unwrap().into_inner(),
            }
        };
        assert!(found.invoices.is_empty());

        let mut bills = VendorBillsClient::new(channel);
        let found = bills
            .batch_get_vendor_bills(BatchGetVendorBillsRequest {
                tenant_id: tenant_id.clone(),
                bill_ids: vec![Uuid::now_v7().to_string()],
            })
            .await
            .unwrap()
            .into_inner();
        assert!(found.bills.is_empty());

        let refused = bills
            .batch_get_vendor_bills(BatchGetVendorBillsRequest {
                tenant_id,
                bill_ids: Vec::new(),
            })
            .await
            .unwrap_err();
        assert_eq!(refused.code(), Code::InvalidArgument);
        server.abort();
    })
    .await;
}
