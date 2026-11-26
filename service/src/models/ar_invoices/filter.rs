use chrono::{DateTime, NaiveDate, Utc};
use uuid::Uuid;

use crate::models::Status;

/// What to leave out of a list.
#[derive(Debug, Default)]
pub struct Filter {
    pub status: Option<Status>,
    pub customer_id: Option<Uuid>,
    /// Has a line from this sales order.
    pub sales_order_id: Option<Uuid>,
    /// Has a line from this delivery.
    pub delivery_id: Option<Uuid>,
    /// Due on or before this date.
    pub due_before: Option<NaiveDate>,
    pub created_after: Option<DateTime<Utc>>,
    pub created_before: Option<DateTime<Utc>>,
}
