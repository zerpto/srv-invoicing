use sea_orm::{
    sea_query::SelectStatement, ColumnTrait, EntityTrait, QueryFilter, QuerySelect, QueryTrait,
};
use uuid::Uuid;

use crate::models::ar_invoice_lines::{Column, Entity};

/// The ids of the tenant's invoices with a line whose `column` is `id`: the
/// subquery of a list filter on what the lines come from.
pub(super) fn with_line(tenant_id: Uuid, column: Column, id: Uuid) -> SelectStatement {
    Entity::find()
        .select_only()
        .column(Column::ArInvoiceId)
        .filter(Column::TenantId.eq(tenant_id))
        .filter(column.eq(id))
        .into_query()
}
