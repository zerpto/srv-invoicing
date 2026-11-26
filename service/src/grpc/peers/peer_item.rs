use uuid::Uuid;

/// What this service needs to know about one of inventory's items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeerItem {
    /// False for an archived item, which takes no new documents.
    pub active: bool,
    pub purchase_account_id: Option<Uuid>,
    pub sales_account_id: Option<Uuid>,
}
