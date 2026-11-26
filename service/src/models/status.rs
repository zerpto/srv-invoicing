use sea_orm::prelude::Decimal;

/// Where a customer invoice or a vendor bill is. Both go through the same
/// statuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Being written; can be edited. A draft whose posting has started
    /// (`posting_started_at`) is still a draft but locked.
    Draft,
    /// Booked; owes its whole total.
    Posted,
    /// Booked; some of it is paid.
    PartiallyPaid,
    /// Booked; nothing is owed.
    Paid,
    /// Reversed; owes nothing. Final.
    Void,
}

impl Status {
    /// Every status, in the order a document goes through them.
    pub const ALL: [Self; 5] = [
        Self::Draft,
        Self::Posted,
        Self::PartiallyPaid,
        Self::Paid,
        Self::Void,
    ];

    /// As stored and as the API writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Posted => "posted",
            Self::PartiallyPaid => "partially_paid",
            Self::Paid => "paid",
            Self::Void => "void",
        }
    }

    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|status| status.as_str() == value)
    }

    /// The status of a booked document that still owes `amount_due` of
    /// `total`, as the monolith's `settle_status`.
    #[must_use]
    pub fn settled(amount_due: Decimal, total: Decimal) -> Self {
        if amount_due <= Decimal::ZERO {
            Self::Paid
        } else if amount_due < total {
            Self::PartiallyPaid
        } else {
            Self::Posted
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_every_status() {
        for status in Status::ALL {
            assert_eq!(Status::parse(status.as_str()), Some(status));
        }
        assert_eq!(Status::parse("open"), None);
    }

    #[test]
    fn settles_from_what_is_owed() {
        let total = Decimal::from(100);
        assert_eq!(Status::settled(total, total), Status::Posted);
        assert_eq!(
            Status::settled(Decimal::from(40), total),
            Status::PartiallyPaid
        );
        assert_eq!(Status::settled(Decimal::ZERO, total), Status::Paid);
    }
}
