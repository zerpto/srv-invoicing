use tonic::transport::Server;
use zerpto_proto::{
    accounting::v1::{
        accounts_server::AccountsServer, journal_entries_server::JournalEntriesServer,
    },
    fulfillment::v1::{
        deliveries_server::DeliveriesServer, goods_receipts_server::GoodsReceiptsServer,
    },
    iam::v1::{authorization_server::AuthorizationServer, tenants_server::TenantsServer},
    inventory::v1::items_server::ItemsServer,
    order::v1::{
        purchase_orders_server::PurchaseOrdersServer, sales_orders_server::SalesOrdersServer,
    },
    partner::v1::{customers_server::CustomersServer, vendors_server::VendorsServer},
    payment::v1::vendor_payments_server::VendorPaymentsServer,
};

use super::{stub::Stub, StubState};

/// IAM and every peer, running until dropped.
pub struct Stubs {
    stub: Stub,
    server: tokio::task::JoinHandle<()>,
}

impl Stubs {
    pub async fn start() -> Self {
        let stub = Stub::default();
        let addr = "127.0.0.1:18791".parse().unwrap();
        let router = Server::builder()
            .add_service(AuthorizationServer::new(stub.clone()))
            .add_service(TenantsServer::new(stub.clone()))
            .add_service(CustomersServer::new(stub.clone()))
            .add_service(VendorsServer::new(stub.clone()))
            .add_service(ItemsServer::new(stub.clone()))
            .add_service(AccountsServer::new(stub.clone()))
            .add_service(JournalEntriesServer::new(stub.clone()))
            .add_service(PurchaseOrdersServer::new(stub.clone()))
            .add_service(SalesOrdersServer::new(stub.clone()))
            .add_service(GoodsReceiptsServer::new(stub.clone()))
            .add_service(DeliveriesServer::new(stub.clone()))
            .add_service(VendorPaymentsServer::new(stub.clone()));
        let server = tokio::spawn(async move {
            router.serve(addr).await.unwrap();
        });
        // Lets the server bind before the first call.
        tokio::task::yield_now().await;
        Self { stub, server }
    }

    /// Reads or changes what the stand-ins do.
    pub fn with<T>(&self, f: impl FnOnce(&mut StubState) -> T) -> T {
        f(&mut self.stub.0.lock().unwrap())
    }
}

impl Drop for Stubs {
    fn drop(&mut self) {
        self.server.abort();
    }
}
