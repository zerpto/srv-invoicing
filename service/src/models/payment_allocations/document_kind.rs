/// What money is applied to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentKind {
    /// A customer invoice.
    ArInvoice,
    /// A vendor bill.
    ApInvoice,
}

impl DocumentKind {
    /// As stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ArInvoice => "ar_invoice",
            Self::ApInvoice => "ap_invoice",
        }
    }
}
