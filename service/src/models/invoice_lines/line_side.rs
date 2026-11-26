use uuid::Uuid;

use crate::grpc::peers::PeerItem;

/// Which side of the books a line is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineSide {
    /// A customer invoice: revenue.
    Sales,
    /// A vendor bill: expense or inventory.
    Purchase,
}

impl LineSide {
    /// The item's account a line of this side is booked to when it names none.
    #[must_use]
    pub const fn default_account(self, item: &PeerItem) -> Option<Uuid> {
        match self {
            Self::Sales => item.sales_account_id,
            Self::Purchase => item.purchase_account_id,
        }
    }
}
