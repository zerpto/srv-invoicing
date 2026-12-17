use zerpto_core::http::ids::ApiIds;

/// The API id prefixes this service reads and writes.
///
/// `zerpto-core` registers none. Invoicing owns the invoice, bill and document kinds (the same
/// prefixes as the monolith); the others are references to records of other services, and must
/// match the owner's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdKind {
    /// Owned by IAM; only read from the token.
    Tenant,
    /// Owned by IAM; only read from the token.
    User,
    /// Owned by partner.
    Customer,
    /// Owned by partner.
    Vendor,
    /// Owned by inventory.
    Item,
    /// Owned by accounting.
    Account,
    /// Owned by accounting. `jen` is the monolith's (and accounting's)
    /// prefix; the REST spec's examples also show `je`.
    JournalEntry,
    /// Owned by the tax service. No line carries one yet.
    TaxRate,
    /// Owned by fulfillment.
    GoodsReceipt,
    /// Owned by fulfillment.
    GoodsReceiptLine,
    /// Owned by order.
    PurchaseOrder,
    /// Owned by order.
    SalesOrder,
    /// Owned by order.
    SalesOrderLine,
    /// A delivery note, owned by fulfillment.
    Delivery,
    /// Owned by fulfillment.
    DeliveryLine,
    /// A customer invoice.
    ArInvoice,
    /// A line of a customer invoice.
    ArInvoiceLine,
    /// A vendor bill.
    ApInvoice,
    /// A line of a vendor bill.
    ApInvoiceLine,
    /// An uploaded vendor invoice file.
    InvoiceDocument,
}

impl IdKind {
    /// The ids of this kind: `<prefix>-<uuid>`.
    #[must_use]
    pub const fn ids(self) -> ApiIds<'static> {
        ApiIds::new(match self {
            Self::Tenant => "ten",
            Self::User => "usr",
            Self::Customer => "cus",
            Self::Vendor => "vnd",
            Self::Item => "itm",
            Self::Account => "acc",
            Self::JournalEntry => "jen",
            Self::TaxRate => "tax",
            Self::GoodsReceipt => "gr",
            Self::GoodsReceiptLine => "grl",
            Self::PurchaseOrder => "po",
            Self::SalesOrder => "so",
            Self::SalesOrderLine => "sol",
            Self::Delivery => "dn",
            Self::DeliveryLine => "dnl",
            Self::ArInvoice => "inv",
            Self::ArInvoiceLine => "invl",
            Self::ApInvoice => "bil",
            Self::ApInvoiceLine => "bll",
            Self::InvoiceDocument => "doc",
        })
    }
}
