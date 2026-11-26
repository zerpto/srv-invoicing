//! Request tests of the vendor bills, ported from the monolith's
//! `tests/requests/bills.rs`.

mod a_bill_for_a_receipt_keeps_its_match;
mod a_silent_peer_refuses_with_503;
mod act;
mod bill_body;
mod confirm_applies_down_payments;
mod confirm_books_and_void_frees_the_receipt;
mod create;
mod create_and_get_a_draft_bill;
mod create_validates_the_input;
mod list_filters_by_purchase_order_and_receipt;
mod list_filters_sorts_and_pages;
mod permissions_and_tenant_isolation;
mod receipt_line;
mod update_changes_a_draft_only;
