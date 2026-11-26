//! Handlers of the `/v1/ar/invoices` endpoints, and of
//! `POST /v1/sales/orders/{id}/invoice`, which makes a customer invoice.

mod confirm;
mod create;
mod create_from_sales_order;
mod find;
mod list;
mod respond;
mod show;
mod update;
mod void;

pub use confirm::confirm;
pub use create::create;
pub use create_from_sales_order::create_from_sales_order;
pub use list::list;
pub use show::show;
pub use update::update;
pub use void::void;
