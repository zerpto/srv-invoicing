use loco_rs::app::AppContext;
use sea_orm::prelude::Decimal;
use uuid::Uuid;
use zerpto_core::{helpers::format_amount, http::problem::Problem};
use zerpto_proto::payment::v1::{
    vendor_payments_client::VendorPaymentsClient, ApplyDownPaymentsRequest,
    DownPaymentOutcome as Proto,
};

use super::{DownPaymentOutcome, DownPaymentRequest, Peer, PeerClients};

/// Asks payment to apply the vendor's unapplied down payments on the bill's purchase orders.
///
/// Payment applies them at most once per bill, so repeating it is safe; when this fails with `503`,
/// whether they were applied is unknown and the caller must repeat it.
///
/// # Errors
///
/// `503 dependency_unavailable`.
pub async fn apply_down_payments(
    ctx: &AppContext,
    request: &DownPaymentRequest<'_>,
) -> Result<DownPaymentOutcome, Problem> {
    let mut client = VendorPaymentsClient::new(PeerClients::require(ctx, Peer::Payment)?.payment);
    let reply = client
        .apply_down_payments(ApplyDownPaymentsRequest {
            tenant_id: request.tenant_id.to_string(),
            ap_invoice_id: request.ap_invoice_id.to_string(),
            vendor_id: request.vendor_id.to_string(),
            purchase_order_ids: request
                .purchase_order_ids
                .iter()
                .map(Uuid::to_string)
                .collect(),
            amount: format_amount(&request.amount),
            currency: request.currency.to_string(),
            date: request.date.format("%Y-%m-%d").to_string(),
        })
        .await
        .map_err(|status| Peer::Payment.failed(&status))?
        .into_inner();
    Ok(match reply.outcome() {
        Proto::Applied => {
            let applied = reply
                .applied_amount
                .parse::<Decimal>()
                .map_err(|_| Peer::Payment.malformed("malformed applied amount"))?;
            if applied < Decimal::ZERO || applied > request.amount {
                return Err(Peer::Payment.malformed("applied more than the bill owes"));
            }
            DownPaymentOutcome::Applied(applied)
        }
        Proto::PeriodClosed => DownPaymentOutcome::PeriodClosed,
        Proto::PayableAccountMissing => DownPaymentOutcome::PayableAccountMissing,
        Proto::AdvanceAccountMissing => DownPaymentOutcome::AdvanceAccountMissing,
        Proto::CurrencyMismatch => DownPaymentOutcome::CurrencyMismatch,
        Proto::Unspecified => {
            return Err(Peer::Payment.malformed("down payment outcome unspecified"))
        }
    })
}
