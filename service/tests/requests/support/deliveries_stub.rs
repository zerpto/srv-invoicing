use tonic::{Request, Response, Status};
use zerpto_proto::fulfillment::v1::{
    deliveries_server::Deliveries, DeliveryLineRef, DeliveryStatus, GetDeliveryRequest,
    GetDeliveryResponse, ListPostedDeliveryLinesRequest, ListPostedDeliveryLinesResponse,
};

use super::{stub::Stub, Fixture};

/// A delivery line fulfillment knows: its delivery, the delivery's status,
/// the order line it delivers, its item and quantity.
type Known = (
    Fixture,
    Fixture,
    DeliveryStatus,
    Fixture,
    Option<Fixture>,
    &'static str,
);

/// The deliveries of `SalesOrder`, oldest first.
const SALES_ORDER: [Known; 4] = [
    (
        Fixture::DeliveryLine,
        Fixture::Delivery,
        DeliveryStatus::Posted,
        Fixture::SalesOrderLine,
        Some(Fixture::Item),
        "40.00",
    ),
    (
        Fixture::DeliveryServiceLine,
        Fixture::Delivery,
        DeliveryStatus::Posted,
        Fixture::SalesOrderServiceLine,
        None,
        "1.00",
    ),
    (
        Fixture::SecondDeliveryLine,
        Fixture::SecondDelivery,
        DeliveryStatus::Posted,
        Fixture::SalesOrderLine,
        Some(Fixture::Item),
        "20.00",
    ),
    (
        Fixture::DraftDeliveryLine,
        Fixture::DraftDelivery,
        DeliveryStatus::Draft,
        Fixture::SalesOrderLine,
        Some(Fixture::Item),
        "10.00",
    ),
];

/// The one delivery of each order whose invoice is refused for its customer
/// or currency.
const OTHER_ORDER: [Known; 1] = [(
    Fixture::OtherOrderDeliveryLine,
    Fixture::OtherOrderDelivery,
    DeliveryStatus::Posted,
    Fixture::SalesOrderLine,
    Some(Fixture::Item),
    "5.00",
)];

#[tonic::async_trait]
impl Deliveries for Stub {
    async fn list_posted_delivery_lines(
        &self,
        request: Request<ListPostedDeliveryLinesRequest>,
    ) -> Result<Response<ListPostedDeliveryLinesResponse>, Status> {
        self.peer()?;
        let request = request.into_inner();
        let is = |fixture: Fixture| request.sales_order_id == fixture.wire();
        let known: &[Known] = if is(Fixture::SalesOrder) {
            &SALES_ORDER
        } else if is(Fixture::ArchivedCustomerOrder)
            || is(Fixture::UnknownCustomerOrder)
            || is(Fixture::UsdSalesOrder)
        {
            &OTHER_ORDER
        } else {
            &[]
        };
        let lines = known
            .iter()
            .filter(|(_, delivery, status, ..)| {
                if request.delivery_ids.is_empty() {
                    *status == DeliveryStatus::Posted
                } else {
                    request.delivery_ids.contains(&delivery.wire())
                }
            })
            .map(
                |(line, delivery, status, order_line, item, quantity)| DeliveryLineRef {
                    line_id: line.wire(),
                    delivery_id: delivery.wire(),
                    delivery_number: "DN-2026-00018".to_string(),
                    delivery_date: "2026-10-17".to_string(),
                    status: (*status).into(),
                    sales_order_id: request.sales_order_id.clone(),
                    sales_order_line_id: order_line.wire(),
                    item_id: item.map(Fixture::wire),
                    quantity: (*quantity).to_string(),
                },
            )
            .collect();
        Ok(Response::new(ListPostedDeliveryLinesResponse { lines }))
    }

    async fn get_delivery(
        &self,
        _request: Request<GetDeliveryRequest>,
    ) -> Result<Response<GetDeliveryResponse>, Status> {
        self.peer()?;
        Err(Status::unimplemented("the stub does not read one delivery"))
    }
}
