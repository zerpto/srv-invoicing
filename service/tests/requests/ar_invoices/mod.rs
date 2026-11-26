//! Request tests of the customer invoices, ported from the monolith's
//! `tests/requests/ar_invoices.rs`.

mod a_delivery_line_is_invoiced_once;
mod a_silent_peer_refuses_with_503;
mod act;
mod confirm_and_void_publish_events;
mod confirm_books_and_void_reverses;
mod confirm_is_safe_to_retry;
mod create;
mod create_and_get_a_draft_invoice;
mod create_validates_the_input;
mod invoice_body;
mod invoice_from_a_sales_order;
mod invoice_from_a_sales_order_refuses;
mod invoice_order;
mod list_filters_by_sales_order_and_delivery;
mod list_filters_sorts_and_pages;
mod period_closed_refuses_and_unfreezes;
mod permissions_and_tenant_isolation;
mod the_same_idempotency_key_creates_one_invoice;
mod update_changes_a_draft_only;
mod update_keeps_sourced_lines;
