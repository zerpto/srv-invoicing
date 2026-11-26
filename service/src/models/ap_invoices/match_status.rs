use crate::models::{ap_invoice_lines, invoice_lines::ReceiptSnapshot};

/// How a bill compares with the orders and receipts behind it, from the
/// snapshot on its lines. There are no tolerances yet, so nothing is
/// `within_tolerance`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchStatus {
    /// No line is for a goods receipt.
    NotApplicable,
    Matched,
    ExceedsTolerance,
}

impl MatchStatus {
    /// As the API writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotApplicable => "not_applicable",
            Self::Matched => "matched",
            Self::ExceedsTolerance => "exceeds_tolerance",
        }
    }

    /// The match of a bill with these lines, as the monolith's `details`.
    #[must_use]
    pub fn of(lines: &[ap_invoice_lines::Model]) -> Self {
        let mut compared = false;
        let mut exceeds = false;
        for line in lines {
            if line.receipt_line_id.is_none() {
                continue;
            }
            compared = true;
            exceeds |= match (line.received_quantity, line.ordered_unit_price) {
                (Some(received), Some(ordered)) => {
                    !ReceiptSnapshot::matches(line.quantity, line.unit_price, received, ordered)
                }
                _ => true,
            };
        }
        match (compared, exceeds) {
            (false, _) => Self::NotApplicable,
            (true, false) => Self::Matched,
            (true, true) => Self::ExceedsTolerance,
        }
    }
}
