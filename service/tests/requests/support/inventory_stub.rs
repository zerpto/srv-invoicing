use tonic::{Request, Response, Status};
use zerpto_proto::inventory::v1::{
    items_server::Items, BatchGetItemsRequest, BatchGetItemsResponse, Item, ItemStatus,
};

use super::{stub::Stub, Fixture};

#[tonic::async_trait]
impl Items for Stub {
    async fn batch_get_items(
        &self,
        request: Request<BatchGetItemsRequest>,
    ) -> Result<Response<BatchGetItemsResponse>, Status> {
        self.peer()?;
        let expense = Some(Fixture::ExpenseAccount.wire());
        let revenue = Some(Fixture::RevenueAccount.wire());
        let known = [
            (
                Fixture::Item,
                ItemStatus::Active,
                expense.clone(),
                revenue.clone(),
            ),
            (
                Fixture::ArchivedItem,
                ItemStatus::Archived,
                expense,
                revenue,
            ),
            (Fixture::BareItem, ItemStatus::Active, None, None),
        ];
        let ids = request.into_inner().item_ids;
        let items = known
            .into_iter()
            .filter(|(item, ..)| ids.contains(&item.wire()))
            .map(|(item, status, purchase, sales)| Item {
                item_id: item.wire(),
                status: status.into(),
                purchase_account_id: purchase,
                sales_account_id: sales,
                ..Default::default()
            })
            .collect();
        Ok(Response::new(BatchGetItemsResponse { items }))
    }
}
