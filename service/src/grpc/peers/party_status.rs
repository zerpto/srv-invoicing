/// Whether a customer or vendor can be used, as partner answers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartyStatus {
    Active,
    Archived,
    NotFound,
}
