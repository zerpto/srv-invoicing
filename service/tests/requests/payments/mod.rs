//! What payment sees of this service: the gRPC reads of invoices and bills,
//! and its events moving their amounts due.

mod a_customer_payment_settles_the_invoice;
mod a_down_payment_is_counted_once;
mod events_in_any_order_converge;
mod invoicing_is_served_over_grpc;
mod payment_events_move_a_bill;

mod current;
mod deliver;
mod due_events;
mod posted;
mod vendor_event;
