use tonic::Status;
use zerpto_core::http::problem::Problem;

/// A service this one asks over gRPC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Peer {
    Iam,
    Partner,
    Inventory,
    Accounting,
    Order,
    Fulfillment,
    Payment,
}

impl Peer {
    /// The `503 dependency_unavailable` every call to this peer fails closed
    /// with (the code the REST contract gives; it is logged, not sent). The
    /// message says which peer.
    #[must_use]
    pub fn unavailable(self) -> Problem {
        let message = match self {
            Self::Iam => "The company's settings could not be checked. Try again shortly.",
            Self::Partner => "The customer or vendor could not be checked. Try again shortly.",
            Self::Inventory => "Items could not be checked. Try again shortly.",
            Self::Accounting => "The ledger could not be reached. Try again shortly.",
            Self::Order => "Orders could not be checked. Try again shortly.",
            Self::Fulfillment => {
                "Goods receipts or deliveries could not be checked. Try again shortly."
            }
            Self::Payment => "Down payments could not be applied. Try again shortly.",
        };
        Problem::service_unavailable("dependency_unavailable", message)
    }

    /// Logs a failed call and answers [`Peer::unavailable`].
    #[must_use]
    pub fn failed(self, status: &Status) -> Problem {
        tracing::error!(peer = ?self, %status, "peer gRPC call failed");
        self.unavailable()
    }

    /// Logs an answer this service cannot use and answers
    /// [`Peer::unavailable`].
    #[must_use]
    pub fn malformed(self, what: &str) -> Problem {
        tracing::error!(peer = ?self, what, "peer sent an answer this service cannot use");
        self.unavailable()
    }
}
