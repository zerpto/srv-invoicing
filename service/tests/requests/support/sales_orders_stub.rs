use tonic::{Request, Response, Status};
use zerpto_proto::order::v1::{
    sales_orders_server::SalesOrders, GetSalesOrderRequest, GetSalesOrderResponse,
    SalesOrder as OrderMessage, SalesOrderLine as OrderLineMessage, SalesOrderStatus,
};

use super::{stub::Stub, Fixture};

/// The sales orders order knows: status, customer and currency. Every one
/// has the same two lines.
const ORDERS: [(Fixture, SalesOrderStatus, Fixture, &str); 7] = [
    (
        Fixture::SalesOrder,
        SalesOrderStatus::Confirmed,
        Fixture::Customer,
        "IDR",
    ),
    (
        Fixture::DraftSalesOrder,
        SalesOrderStatus::Draft,
        Fixture::Customer,
        "IDR",
    ),
    (
        Fixture::CancelledSalesOrder,
        SalesOrderStatus::Cancelled,
        Fixture::Customer,
        "IDR",
    ),
    (
        Fixture::EmptySalesOrder,
        SalesOrderStatus::Confirmed,
        Fixture::Customer,
        "IDR",
    ),
    (
        Fixture::ArchivedCustomerOrder,
        SalesOrderStatus::PartiallyDelivered,
        Fixture::ArchivedCustomer,
        "IDR",
    ),
    (
        Fixture::UnknownCustomerOrder,
        SalesOrderStatus::Delivered,
        Fixture::UnknownCustomer,
        "IDR",
    ),
    (
        Fixture::UsdSalesOrder,
        SalesOrderStatus::Invoiced,
        Fixture::Customer,
        "USD",
    ),
];

#[tonic::async_trait]
impl SalesOrders for Stub {
    async fn get_sales_order(
        &self,
        request: Request<GetSalesOrderRequest>,
    ) -> Result<Response<GetSalesOrderResponse>, Status> {
        self.peer()?;
        let id = request.into_inner().sales_order_id;
        let sales_order = ORDERS
            .into_iter()
            .find(|(order, ..)| order.wire() == id)
            .map(|(order, status, customer, currency)| OrderMessage {
                sales_order_id: order.wire(),
                status: status.into(),
                customer_id: customer.wire(),
                currency: currency.to_string(),
                number: "SO-2026-00042".to_string(),
                lines: vec![
                    OrderLineMessage {
                        line_id: Fixture::SalesOrderLine.wire(),
                        item_id: Some(Fixture::Item.wire()),
                        quantity: "100.00".to_string(),
                        description: "Kertas A4 80 gsm (rim)".to_string(),
                        unit_price: "65000.00".to_string(),
                        account_id: Fixture::RevenueAccount.wire(),
                    },
                    OrderLineMessage {
                        line_id: Fixture::SalesOrderServiceLine.wire(),
                        item_id: None,
                        quantity: "1.00".to_string(),
                        description: "Ongkos kirim".to_string(),
                        unit_price: "150000.00".to_string(),
                        account_id: Fixture::RevenueAccount.wire(),
                    },
                ],
            });
        Ok(Response::new(GetSalesOrderResponse { sales_order }))
    }
}
