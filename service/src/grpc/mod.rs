//! This service's gRPC server and its clients.
//!
//! The health service is in `zerpto_core::grpc` and the IAM permission client in
//! `zerpto_core::iam`; other contracts come from the `zerpto-proto` crate (`contract.proto`, see
//! `proto/README.md`).
//!
//! - Served: `customer_invoices` and `vendor_bills`
//!   (`zerpto.invoicing.v1`), which this service owns. `OpenDocuments` of the
//!   same package is not served yet.
//! - Clients of peers: `peers`, never copied here.

mod customer_invoice_message;
mod customer_invoices;
mod id_list;
mod internal_error;
pub mod peers;
pub mod server;
mod uuid_field;
mod vendor_bill_message;
mod vendor_bills;

pub use customer_invoices::CustomerInvoicesService;
pub use vendor_bills::VendorBillsService;
