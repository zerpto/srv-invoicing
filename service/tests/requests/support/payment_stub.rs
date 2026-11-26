use tonic::{Request, Response, Status};
use zerpto_proto::payment::v1::{
    vendor_payments_server::VendorPayments, ApplyDownPaymentsRequest, ApplyDownPaymentsResponse,
    DownPaymentOutcome,
};

use super::stub::Stub;

#[tonic::async_trait]
impl VendorPayments for Stub {
    async fn apply_down_payments(
        &self,
        request: Request<ApplyDownPaymentsRequest>,
    ) -> Result<Response<ApplyDownPaymentsResponse>, Status> {
        self.peer()?;
        let mut state = self.0.lock().unwrap();
        let applied = state
            .down_payment
            .clone()
            .unwrap_or_else(|| "0.00".to_string());
        state.down_payment_requests.push(request.into_inner());
        Ok(Response::new(ApplyDownPaymentsResponse {
            outcome: DownPaymentOutcome::Applied.into(),
            applied_amount: applied,
            ..Default::default()
        }))
    }
}
