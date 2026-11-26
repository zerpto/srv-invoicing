use loco_rs::app::AppContext;
use tonic::{Request, Response, Status};
use zerpto_proto::invoicing::v1::{
    vendor_bills_server::VendorBills, BatchGetVendorBillsRequest, BatchGetVendorBillsResponse,
};

use super::{
    id_list::id_list, internal_error::internal_error, uuid_field::uuid_field,
    vendor_bill_message::vendor_bill_message,
};
use crate::models::ap_invoices;

/// The `zerpto.invoicing.v1.VendorBills` gRPC service: reads of a tenant's
/// vendor bills, from live data. It changes nothing.
pub struct VendorBillsService {
    ctx: AppContext,
}

impl VendorBillsService {
    #[must_use]
    pub const fn new(ctx: AppContext) -> Self {
        Self { ctx }
    }
}

#[tonic::async_trait]
impl VendorBills for VendorBillsService {
    async fn batch_get_vendor_bills(
        &self,
        request: Request<BatchGetVendorBillsRequest>,
    ) -> Result<Response<BatchGetVendorBillsResponse>, Status> {
        let request = request.into_inner();
        let tenant_id = uuid_field(&request.tenant_id, "tenant_id")?;
        let ids = id_list(&request.bill_ids, "bill_ids")?;
        let bills = ap_invoices::Model::find_many_for_tenant(&self.ctx.db, tenant_id, &ids)
            .await
            .map_err(internal_error)?
            .iter()
            .map(vendor_bill_message)
            .collect::<Result<_, _>>()?;
        Ok(Response::new(BatchGetVendorBillsResponse { bills }))
    }
}
