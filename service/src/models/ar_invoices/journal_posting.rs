use sea_orm::prelude::Decimal;
use uuid::Uuid;
use zerpto_proto::accounting::v1::JournalSourceType;

use super::Model;
use crate::{
    grpc::peers::{JournalLine, JournalPosting},
    models::{ar_invoice_lines, invoice_lines::by_account},
};

impl Model {
    /// The entry the invoice books, as the monolith's `book`: Dr the receivable for the total, Cr
    /// each line's account for its subtotal (one line per account, in the order the lines first use
    /// it).
    ///
    /// Dated on the invoice date. The same frozen invoice always gives the same entry.
    pub(super) fn journal_posting(
        &self,
        receivable: Uuid,
        lines: &[ar_invoice_lines::Model],
    ) -> JournalPosting {
        let mut entry = vec![JournalLine {
            account_id: receivable,
            description: Some(format!("Receivable {}", self.number)),
            debit: self.total,
            credit: Decimal::ZERO,
        }];
        entry.extend(
            by_account(lines.iter().map(|l| (l.account_id, l.line_subtotal)))
                .into_iter()
                .map(|(account_id, credit)| JournalLine {
                    account_id,
                    description: None,
                    debit: Decimal::ZERO,
                    credit,
                }),
        );
        JournalPosting {
            tenant_id: self.tenant_id,
            source_type: JournalSourceType::ArInvoice,
            source_id: self.id,
            date: self.invoice_date,
            description: format!("Customer invoice {}", self.number),
            currency: self.currency.clone(),
            lines: entry,
        }
    }
}
