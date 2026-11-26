/// Why a vendor bill was refused, as the monolith's `BillError`. What is
/// wrong with its lines or currency is a `LineError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BillError {
    UnknownVendor,
    /// A receipt line that does not exist, or whose order line does not.
    UnknownReceipt,
    UnknownDocument,
    ReceiptNotPosted,
    /// Another bill that is not void, or another line of this one, covers
    /// the receipt line.
    ReceiptAlreadyBilled,
    /// The receipt is for an order of another vendor.
    VendorMismatch,
    DocumentAlreadyUsed,
    /// Only a draft can be edited.
    NotEditable,
    /// The draft is being posted; post it again to finish.
    BeingPosted,
    /// Only a draft can be posted.
    NotDraft,
    /// Only a posted bill can be voided.
    NotPosted,
    PaymentAllocated,
    /// A line bills more than was received, or at another price than
    /// ordered.
    ThreeWayMismatch,
    PeriodClosed,
    /// Accounting or payment refused an account.
    UnknownAccount,
    /// Accounting or payment refused the currency.
    CurrencyMismatch,
    PayableAccountMissing,
    AdvanceAccountMissing,
    /// The bill changed while it was being posted.
    Changed,
    /// Accounting holds another entry for this bill, or reversed it.
    PostingConflict,
}
