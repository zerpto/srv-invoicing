use loco_rs::app::AppContext;
use sea_orm::prelude::Decimal;
use tonic::{Request, Response, Status};
use zerpto_core::helpers::format_amount;
use zerpto_proto::invoicing::v1::{
    customer_invoices_server::CustomerInvoices, BatchGetCustomerInvoicesRequest,
    BatchGetCustomerInvoicesResponse, GetCustomerBalanceRequest, GetCustomerBalanceResponse,
};

use super::{
    customer_invoice_message::customer_invoice_message, id_list::id_list,
    internal_error::internal_error, uuid_field::uuid_field,
};
use crate::models::{ar_invoices, customer_prepayments};

/// The `zerpto.invoicing.v1.CustomerInvoices` gRPC service: reads of a
/// tenant's customer invoices, from live data. It changes nothing.
pub struct CustomerInvoicesService {
    ctx: AppContext,
}

impl CustomerInvoicesService {
    #[must_use]
    pub const fn new(ctx: AppContext) -> Self {
        Self { ctx }
    }
}

#[tonic::async_trait]
impl CustomerInvoices for CustomerInvoicesService {
    async fn batch_get_customer_invoices(
        &self,
        request: Request<BatchGetCustomerInvoicesRequest>,
    ) -> Result<Response<BatchGetCustomerInvoicesResponse>, Status> {
        let request = request.into_inner();
        let tenant_id = uuid_field(&request.tenant_id, "tenant_id")?;
        let ids = id_list(&request.invoice_ids, "invoice_ids")?;
        let invoices = ar_invoices::Model::find_many_for_tenant(&self.ctx.db, tenant_id, &ids)
            .await
            .map_err(internal_error)?
            .iter()
            .map(customer_invoice_message)
            .collect::<Result<_, _>>()?;
        Ok(Response::new(BatchGetCustomerInvoicesResponse { invoices }))
    }

    async fn get_customer_balance(
        &self,
        request: Request<GetCustomerBalanceRequest>,
    ) -> Result<Response<GetCustomerBalanceResponse>, Status> {
        let request = request.into_inner();
        let tenant_id = uuid_field(&request.tenant_id, "tenant_id")?;
        let customer_id = uuid_field(&request.customer_id, "customer_id")?;
        let unpaid = ar_invoices::Model::unpaid_amount(&self.ctx.db, tenant_id, customer_id)
            .await
            .map_err(internal_error)?;
        // No customer credit notes exist yet, so only unallocated payments.
        let unapplied =
            customer_prepayments::Model::unapplied_amount(&self.ctx.db, tenant_id, customer_id)
                .await
                .map_err(internal_error)?
                .max(Decimal::ZERO);
        Ok(Response::new(GetCustomerBalanceResponse {
            unpaid_amount: format_amount(&unpaid),
            unapplied_amount: format_amount(&unapplied),
            balance: format_amount(&(unpaid - unapplied)),
        }))
    }
}
