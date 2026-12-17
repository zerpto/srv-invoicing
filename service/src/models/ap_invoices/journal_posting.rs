use sea_orm::prelude::Decimal;
use uuid::Uuid;
use zerpto_proto::accounting::v1::JournalSourceType;

use super::Model;
use crate::{
    grpc::peers::{JournalLine, JournalPosting},
    models::{ap_invoice_lines, invoice_lines::by_account},
};

impl Model {
    /// The entry the bill books, as the monolith's `try_confirm`: Dr each line's account for its
    /// subtotal (one line per account, in the order the lines first use it), Cr the payable for the
    /// total.
    ///
    /// Dated on the invoice date. The same frozen bill always gives the same entry.
    pub(super) fn journal_posting(
        &self,
        payable: Uuid,
        lines: &[ap_invoice_lines::Model],
    ) -> JournalPosting {
        let mut entry: Vec<JournalLine> =
            by_account(lines.iter().map(|l| (l.account_id, l.line_subtotal)))
                .into_iter()
                .map(|(account_id, debit)| JournalLine {
                    account_id,
                    description: None,
                    debit,
                    credit: Decimal::ZERO,
                })
                .collect();
        entry.push(JournalLine {
            account_id: payable,
            description: Some(format!("Payable {}", self.number)),
            debit: Decimal::ZERO,
            credit: self.total,
        });
        JournalPosting {
            tenant_id: self.tenant_id,
            source_type: JournalSourceType::ApInvoice,
            source_id: self.id,
            date: self.invoice_date,
            description: format!("Vendor bill {}", self.number),
            currency: self.currency.clone(),
            lines: entry,
        }
    }
}
