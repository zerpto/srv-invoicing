/// Why a customer invoice was refused, as the monolith's `InvoiceError`. What
/// is wrong with its lines or currency is a `LineError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvoiceError {
    UnknownCustomer,
    CustomerArchived,
    /// Only a draft can be edited.
    NotEditable,
    /// The draft is being posted; post it again to finish.
    BeingPosted,
    /// Only a draft can be posted.
    NotPostable,
    NoLines,
    /// Only a posted invoice can be voided.
    NotVoidable,
    PaymentAllocated,
    PeriodClosed,
    /// Accounting refused an account of the entry.
    UnknownAccount,
    /// Accounting refused the currency of the entry.
    CurrencyMismatch,
    ReceivableAccountMissing,
    /// The invoice changed while it was being posted.
    Changed,
    /// Accounting holds another entry for this invoice, or reversed it.
    PostingConflict,
    /// The sales order is a draft or cancelled.
    OrderNotInvoiceable,
    /// The sales order has no posted delivery line left to invoice.
    NothingToInvoice,
    /// A delivery id that is not a delivery of the sales order.
    UnknownDelivery,
    /// A delivery that is not posted yet.
    DeliveryNotPosted,
    /// Every line of a delivery asked for is on an invoice that is not void.
    DeliveryAlreadyInvoiced,
    /// A line id sent on a change that is not a line of this invoice (or is
    /// sent twice).
    UnknownInvoiceLine,
    /// A change gives a line made from a delivery another item.
    SourcedLineItemChanged,
    /// A change raises a line made from a delivery above the delivered
    /// quantity.
    QuantityExceedsDelivered,
}
