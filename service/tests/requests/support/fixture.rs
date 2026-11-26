use uuid::Uuid;
use zerpto_invoicing::http::IdKind;

/// The users and records the stand-ins know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fixture {
    /// May do everything.
    Owner,
    /// Holds only `ar.read` and `ap.read`.
    Reader,
    /// Holds nothing.
    Outsider,
    /// Pays in 30 days.
    Customer,
    ArchivedCustomer,
    /// Is paid in 14 days.
    Vendor,
    OtherVendor,
    ArchivedVendor,
    ExpenseAccount,
    RevenueAccount,
    /// A grouping account: nothing can be posted to it.
    HeaderAccount,
    /// Accounts Receivable (1-1300).
    ReceivableAccount,
    /// Accounts Payable (2-1100).
    PayableAccount,
    /// With a purchase and a sales account.
    Item,
    ArchivedItem,
    /// It has no accounts.
    BareItem,
    /// An order of `Vendor`.
    PurchaseOrder,
    /// Its line: ordered at 52000.00, booked to `ExpenseAccount`.
    PurchaseOrderLine,
    /// An order line of `OtherVendor`.
    OtherVendorOrderLine,
    /// A posted receipt of `PurchaseOrder`.
    GoodsReceipt,
    /// Its line: 60 received of `PurchaseOrderLine`.
    ReceiptLine,
    /// A line of a draft receipt.
    DraftReceiptLine,
    /// A posted receipt line of `OtherVendorOrderLine`.
    OtherVendorReceiptLine,
    /// A customer partner does not know.
    UnknownCustomer,
    /// A confirmed sales order of `Customer`, in IDR, with two lines and
    /// three deliveries: `Delivery` and `SecondDelivery` posted,
    /// `DraftDelivery` not.
    SalesOrder,
    /// Its line of `Item`: 100 ordered at 65000.00, booked to `RevenueAccount`.
    SalesOrderLine,
    /// Its line without an item: 1 at 150000.00, booked to `RevenueAccount`.
    SalesOrderServiceLine,
    DraftSalesOrder,
    CancelledSalesOrder,
    /// Confirmed, with no delivery.
    EmptySalesOrder,
    /// Partially delivered, for `ArchivedCustomer`.
    ArchivedCustomerOrder,
    /// Delivered, for `UnknownCustomer`.
    UnknownCustomerOrder,
    /// Invoiced, in USD.
    UsdSalesOrder,
    /// Posted: 40 of `SalesOrderLine` and 1 of `SalesOrderServiceLine`.
    Delivery,
    DeliveryLine,
    DeliveryServiceLine,
    /// Posted: 20 of `SalesOrderLine`.
    SecondDelivery,
    SecondDeliveryLine,
    /// A draft: 10 of `SalesOrderLine`.
    DraftDelivery,
    DraftDeliveryLine,
    /// The one posted delivery of the orders other than `SalesOrder`.
    OtherOrderDelivery,
    OtherOrderDeliveryLine,
}

impl Fixture {
    pub const fn uuid(self) -> Uuid {
        Uuid::from_u128(0x0192_f000_0000_7000_8000_0000_0000_0000 + self as u128)
    }

    /// The API id; users are written as IAM writes them.
    pub fn id(self) -> String {
        let kind = match self {
            Self::Owner | Self::Reader | Self::Outsider => return format!("usr-{}", self.uuid()),
            Self::Customer | Self::ArchivedCustomer | Self::UnknownCustomer => IdKind::Customer,
            Self::Vendor | Self::OtherVendor | Self::ArchivedVendor => IdKind::Vendor,
            Self::ExpenseAccount
            | Self::RevenueAccount
            | Self::HeaderAccount
            | Self::ReceivableAccount
            | Self::PayableAccount => IdKind::Account,
            Self::Item | Self::ArchivedItem | Self::BareItem => IdKind::Item,
            Self::GoodsReceipt => IdKind::GoodsReceipt,
            Self::ReceiptLine | Self::DraftReceiptLine | Self::OtherVendorReceiptLine => {
                IdKind::GoodsReceiptLine
            }
            Self::SalesOrder
            | Self::DraftSalesOrder
            | Self::CancelledSalesOrder
            | Self::EmptySalesOrder
            | Self::ArchivedCustomerOrder
            | Self::UnknownCustomerOrder
            | Self::UsdSalesOrder => IdKind::SalesOrder,
            Self::SalesOrderLine | Self::SalesOrderServiceLine => IdKind::SalesOrderLine,
            Self::Delivery
            | Self::SecondDelivery
            | Self::DraftDelivery
            | Self::OtherOrderDelivery => IdKind::Delivery,
            Self::DeliveryLine
            | Self::DeliveryServiceLine
            | Self::SecondDeliveryLine
            | Self::DraftDeliveryLine
            | Self::OtherOrderDeliveryLine => IdKind::DeliveryLine,
            Self::PurchaseOrder => IdKind::PurchaseOrder,
            // Never written on HTTP by invoicing.
            Self::PurchaseOrderLine | Self::OtherVendorOrderLine => {
                return self.uuid().to_string();
            }
        };
        kind.ids().encode(&self.uuid())
    }

    /// The plain UUID, as the wire carries it.
    pub fn wire(self) -> String {
        self.uuid().to_string()
    }
}
