use chrono::{NaiveDate, Utc};
use chrono_tz::Tz;

/// The settings of a tenant this service needs, from IAM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantSettings {
    /// ISO 4217 code; invoices and bills are in it.
    pub base_currency: String,
    /// Where the tenant is; decides its today.
    pub timezone: Tz,
}

impl TenantSettings {
    /// The tenant's date now, as the monolith's `tenants::Model::today`: the
    /// date a void is booked on.
    #[must_use]
    pub fn today(&self) -> NaiveDate {
        Utc::now().with_timezone(&self.timezone).date_naive()
    }
}
