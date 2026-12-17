use serde::Deserialize;
use zerpto_core::http::{filters::QueryParam, problem::Problem};

use crate::{
    http::{
        v1::requests::{id_filter::id_filter, list_sort::list_sort, list_status::list_status},
        IdKind,
    },
    models::{ap_invoices::Filter, Sort},
};

/// The query of `GET /v1/ap/invoices`, besides the paging.
#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub status: Option<String>,
    pub vendor_id: Option<String>,
    pub purchase_order_id: Option<String>,
    pub goods_receipt_id: Option<String>,
    pub due_before: Option<String>,
    pub sort: Option<String>,
    pub created_after: Option<String>,
    pub created_before: Option<String>,
}

impl ListQuery {
    /// # Errors
    ///
    /// `400` for an unknown `status` or `sort`, or a malformed date or time.
    pub fn into_domain(self) -> Result<(Filter, Sort), Problem> {
        let sort = list_sort(self.sort.as_deref())?;
        let filter = Filter {
            status: list_status(self.status.as_deref())?,
            // An id that is not one of its kind matches nothing.
            vendor_id: self
                .vendor_id
                .as_deref()
                .map(|id| id_filter(IdKind::Vendor, id)),
            purchase_order_id: self
                .purchase_order_id
                .as_deref()
                .map(|id| id_filter(IdKind::PurchaseOrder, id)),
            goods_receipt_id: self
                .goods_receipt_id
                .as_deref()
                .map(|id| id_filter(IdKind::GoodsReceipt, id)),
            due_before: QueryParam::new(
                self.due_before.as_deref(),
                "due_before",
                "invalid_due_before",
            )
            .date()?,
            created_after: QueryParam::new(
                self.created_after.as_deref(),
                "created_after",
                "invalid_created_after",
            )
            .timestamp()?,
            created_before: QueryParam::new(
                self.created_before.as_deref(),
                "created_before",
                "invalid_created_before",
            )
            .timestamp()?,
        };
        Ok((filter, sort))
    }
}
