//! What this service asks of its peers over gRPC.
//!
//! Every call fails closed with `503` when the peer cannot answer, `unimplemented` included. Never
//! call one while a database transaction is open: ask first and pass the answer in.
//!
//! - IAM (`zerpto.iam.v1.Tenants`): `tenant` (base currency, today).
//! - Partner (`zerpto.partner.v1`): `customer`, `vendor`.
//! - Inventory (`zerpto.inventory.v1.Items`): `items`.
//! - Accounting (`zerpto.accounting.v1`): `postable_accounts`,
//!   `control_account`, `post_journal_entry`, `reverse_journal_entry`.
//! - Order (`zerpto.order.v1`): `purchase_order_lines` (`PurchaseOrders`),
//!   `sales_order` (`SalesOrders`).
//! - Fulfillment (`zerpto.fulfillment.v1`): `goods_receipt_lines`
//!   (`GoodsReceipts`), `delivery_lines` (`Deliveries`).
//! - Payment (`zerpto.payment.v1.VendorPayments`): `apply_down_payments`.

mod apply_down_payments;
mod control_account;
mod customer;
mod delivery_line_ref;
mod delivery_lines;
mod down_payment_outcome;
mod down_payment_request;
mod goods_receipt_lines;
mod items;
mod journal_line;
mod journal_posting;
mod order_line_ref;
mod party_status;
mod peer;
mod peer_clients;
mod peer_item;
mod peer_party;
mod peer_settings;
mod post_journal_entry;
mod postable_accounts;
mod posting_outcome;
mod purchase_order_lines;
mod receipt_line_ref;
mod reversal_outcome;
mod reverse_journal_entry;
mod sales_order;
mod sales_order_line_ref;
mod sales_order_ref;
mod tenant;
mod tenant_settings;
mod vendor;

pub use apply_down_payments::apply_down_payments;
pub use control_account::control_account;
pub use customer::customer;
pub use delivery_line_ref::DeliveryLineRef;
pub use delivery_lines::delivery_lines;
pub use down_payment_outcome::DownPaymentOutcome;
pub use down_payment_request::DownPaymentRequest;
pub use goods_receipt_lines::goods_receipt_lines;
pub use items::items;
pub use journal_line::JournalLine;
pub use journal_posting::JournalPosting;
pub use order_line_ref::OrderLineRef;
pub use party_status::PartyStatus;
pub use peer::Peer;
pub use peer_clients::PeerClients;
pub use peer_item::PeerItem;
pub use peer_party::PeerParty;
pub use peer_settings::PeerSettings;
pub use post_journal_entry::post_journal_entry;
pub use postable_accounts::postable_accounts;
pub use posting_outcome::PostingOutcome;
pub use purchase_order_lines::purchase_order_lines;
pub use receipt_line_ref::ReceiptLineRef;
pub use reversal_outcome::ReversalOutcome;
pub use reverse_journal_entry::reverse_journal_entry;
pub use sales_order::sales_order;
pub use sales_order_line_ref::SalesOrderLineRef;
pub use sales_order_ref::SalesOrderRef;
pub use tenant::tenant;
pub use tenant_settings::TenantSettings;
pub use vendor::vendor;
