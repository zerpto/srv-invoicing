//! How a refused request answers: one `From` per domain error, so handlers and
//! checks use `?`. The messages are the monolith's. The code is logged, not
//! sent; clients go by the status.

mod bill_error;
mod invoice_error;
mod line_error;
