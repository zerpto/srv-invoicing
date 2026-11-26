//! Stand-ins for IAM and the peers on the port `config/test.yaml` points at,
//! fixed records they know, signed tokens and a request helper.

mod accounting_stub;
mod call;
mod deliveries_stub;
mod fixture;
mod fulfillment_stub;
mod iam_stub;
mod inventory_stub;
mod order_stub;
mod partner_stub;
mod payment_stub;
mod sales_orders_stub;
mod stub;
mod stub_state;
mod stubs;
mod token_for;

pub use call::call;
pub use fixture::Fixture;
pub use stub_state::StubState;
pub use stubs::Stubs;
pub use token_for::token_for;
