use tonic::{Request, Response, Status};
use zerpto_proto::fulfillment::v1::{
    goods_receipts_server::GoodsReceipts, BatchGetGoodsReceiptLinesRequest,
    BatchGetGoodsReceiptLinesResponse, GoodsReceiptLineRef, GoodsReceiptStatus,
    ListPostedGoodsReceiptLinesRequest, ListPostedGoodsReceiptLinesResponse,
};

use super::{stub::Stub, Fixture};

#[tonic::async_trait]
impl GoodsReceipts for Stub {
    async fn batch_get_goods_receipt_lines(
        &self,
        request: Request<BatchGetGoodsReceiptLinesRequest>,
    ) -> Result<Response<BatchGetGoodsReceiptLinesResponse>, Status> {
        self.peer()?;
        let ids = request.into_inner().line_ids;
        let known = [
            (
                Fixture::ReceiptLine,
                GoodsReceiptStatus::Posted,
                Fixture::PurchaseOrderLine,
            ),
            (
                Fixture::DraftReceiptLine,
                GoodsReceiptStatus::Draft,
                Fixture::PurchaseOrderLine,
            ),
            (
                Fixture::OtherVendorReceiptLine,
                GoodsReceiptStatus::Posted,
                Fixture::OtherVendorOrderLine,
            ),
        ];
        let lines = known
            .into_iter()
            .filter(|(line, ..)| ids.contains(&line.wire()))
            .map(|(line, status, order_line)| GoodsReceiptLineRef {
                line_id: line.wire(),
                goods_receipt_id: Fixture::GoodsReceipt.wire(),
                status: status.into(),
                purchase_order_id: Fixture::PurchaseOrder.wire(),
                purchase_order_line_id: order_line.wire(),
                item_id: None,
                quantity: "60.00".to_string(),
                received_date: "2026-10-17".to_string(),
                vendor_id: String::new(),
                goods_receipt_number: "GR-2026-00031".to_string(),
            })
            .collect();
        Ok(Response::new(BatchGetGoodsReceiptLinesResponse { lines }))
    }

    async fn list_posted_goods_receipt_lines(
        &self,
        _request: Request<ListPostedGoodsReceiptLinesRequest>,
    ) -> Result<Response<ListPostedGoodsReceiptLinesResponse>, Status> {
        self.peer()?;
        Err(Status::unimplemented(
            "the stub does not list posted receipt lines",
        ))
    }
}
