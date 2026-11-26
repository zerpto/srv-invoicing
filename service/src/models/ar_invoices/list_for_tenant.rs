use loco_rs::{model::query::PageResponse, prelude::*};

use super::{with_line::with_line, Column, Entity, Filter, Model};
use crate::models::{ar_invoice_lines, Sort, SortField};

impl Model {
    /// A page of the tenant's invoices.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn list_for_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        filter: &Filter,
        sort: Sort,
        pagination: &query::PaginationQuery,
    ) -> ModelResult<PageResponse<Self>> {
        let mut condition = Condition::all().add(Column::TenantId.eq(tenant_id));
        if let Some(status) = filter.status {
            condition = condition.add(Column::Status.eq(status.as_str()));
        }
        if let Some(customer_id) = filter.customer_id {
            condition = condition.add(Column::CustomerId.eq(customer_id));
        }
        for (column, id) in [
            (
                ar_invoice_lines::Column::SalesOrderId,
                filter.sales_order_id,
            ),
            (ar_invoice_lines::Column::DeliveryId, filter.delivery_id),
        ] {
            if let Some(id) = id {
                condition = condition.add(Column::Id.in_subquery(with_line(tenant_id, column, id)));
            }
        }
        if let Some(date) = filter.due_before {
            condition = condition.add(Column::DueDate.lte(date));
        }
        if let Some(after) = filter.created_after {
            condition = condition.add(Column::CreatedAt.gt(after.fixed_offset()));
        }
        if let Some(before) = filter.created_before {
            condition = condition.add(Column::CreatedAt.lt(before.fixed_offset()));
        }
        let column = match sort.field {
            SortField::CreatedAt => Column::CreatedAt,
            SortField::InvoiceDate => Column::InvoiceDate,
            SortField::DueDate => Column::DueDate,
            SortField::Number => Column::Number,
        };
        let order = if sort.descending {
            Order::Desc
        } else {
            Order::Asc
        };
        // `id` breaks ties so pages never overlap.
        let select = Entity::find()
            .order_by(column, order.clone())
            .order_by(Column::Id, order);
        query::paginate(db, select, Some(condition), pagination)
            .await
            .map_err(ModelError::wrap)
    }
}
