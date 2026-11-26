use tonic::{Request, Response, Status};
use zerpto_proto::order::v1::{
    purchase_orders_server::PurchaseOrders, BatchGetPurchaseOrderLinesRequest,
    BatchGetPurchaseOrderLinesResponse, BatchGetPurchaseOrdersRequest,
    BatchGetPurchaseOrdersResponse, PurchaseOrderLineRef, PurchaseOrderStatus,
};

use super::{stub::Stub, Fixture};

#[tonic::async_trait]
impl PurchaseOrders for Stub {
    async fn batch_get_purchase_order_lines(
        &self,
        request: Request<BatchGetPurchaseOrderLinesRequest>,
    ) -> Result<Response<BatchGetPurchaseOrderLinesResponse>, Status> {
        self.peer()?;
        let ids = request.into_inner().line_ids;
        let known = [
            (Fixture::PurchaseOrderLine, Fixture::Vendor),
            (Fixture::OtherVendorOrderLine, Fixture::OtherVendor),
        ];
        let lines = known
            .into_iter()
            .filter(|(line, _)| ids.contains(&line.wire()))
            .map(|(line, vendor)| PurchaseOrderLineRef {
                line_id: line.wire(),
                purchase_order_id: Fixture::PurchaseOrder.wire(),
                status: PurchaseOrderStatus::Approved.into(),
                vendor_id: vendor.wire(),
                quantity: "100.00".to_string(),
                currency: "IDR".to_string(),
                unit_price: "52000.00".to_string(),
                account_id: Fixture::ExpenseAccount.wire(),
                description: "Kertas A4 80 gsm".to_string(),
                ..Default::default()
            })
            .collect();
        Ok(Response::new(BatchGetPurchaseOrderLinesResponse { lines }))
    }

    async fn batch_get_purchase_orders(
        &self,
        _request: Request<BatchGetPurchaseOrdersRequest>,
    ) -> Result<Response<BatchGetPurchaseOrdersResponse>, Status> {
        Err(Status::unimplemented("invoicing does not ask for orders"))
    }
}
