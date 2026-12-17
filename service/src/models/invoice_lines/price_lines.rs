use std::{collections::HashMap, hash::BuildHasher};

use sea_orm::prelude::Decimal;
use uuid::Uuid;

use super::{
    line_account::line_account, line_item::line_item, LineError, LineSide, NewLine, PricedLine,
    PricedLines, ReceiptSnapshot,
};
use crate::{grpc::peers::PeerItem, http::IdKind};

/// Checks each line against what the peers said about the tenant's items,
/// accounts and (for bills) receipts, and works out the amounts. There are no
/// tax rates yet, so no line carries tax.
///
/// `receipts` holds the receipt lines the caller has already checked, by
/// receipt line id.
///
/// # Errors
///
/// The first refused line's [`LineError`].
pub fn price_lines<S1: BuildHasher, S2: BuildHasher, S3: BuildHasher>(
    lines: Vec<NewLine>,
    side: LineSide,
    items: &HashMap<Uuid, PeerItem, S1>,
    accounts: &HashMap<Uuid, bool, S2>,
    receipts: &HashMap<Uuid, ReceiptSnapshot, S3>,
) -> Result<PricedLines, LineError> {
    let mut priced = Vec::with_capacity(lines.len());
    for line in lines {
        if line.tax_rate_id.is_some() {
            return Err(LineError::UnknownTaxRate);
        }
        let item = line_item(&line, items)?;
        let receipt = match side {
            LineSide::Sales => None,
            LineSide::Purchase => line
                .receipt_line_id
                .as_deref()
                .and_then(|id| IdKind::GoodsReceiptLine.ids().parse(id))
                .and_then(|id| receipts.get(&id)),
        };
        let account_id = line_account(&line, item.map(|(_, item)| item), receipt, side, accounts)?;
        let subtotal = line
            .quantity
            .checked_mul(line.unit_price)
            .ok_or(LineError::AmountTooLarge)?
            .round_dp(2);
        priced.push(PricedLine {
            id: None,
            item_id: item.map(|(id, _)| id),
            account_id,
            description: line.description,
            quantity: line.quantity,
            unit_price: line.unit_price,
            subtotal,
            tax: Decimal::ZERO,
            receipt: receipt.cloned(),
            delivery: None,
        });
    }
    PricedLines::of(priced)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(account: Option<Uuid>, quantity: i64, price: &str) -> NewLine {
        NewLine {
            item_id: None,
            receipt_line_id: None,
            tax_rate_id: None,
            account_id: account.map(|id| IdKind::Account.ids().encode(&id)),
            description: "x".to_string(),
            quantity: Decimal::from(quantity),
            unit_price: price.parse().unwrap(),
        }
    }

    #[test]
    fn adds_up_the_lines() {
        let account = Uuid::now_v7();
        let accounts = HashMap::from([(account, true)]);
        let priced = price_lines(
            vec![
                line(Some(account), 30, "65000"),
                line(Some(account), 2, "250000.50"),
            ],
            LineSide::Sales,
            &HashMap::new(),
            &accounts,
            &HashMap::new(),
        )
        .unwrap();
        assert_eq!(priced.subtotal, "2450001.00".parse::<Decimal>().unwrap());
        assert_eq!(priced.total, priced.subtotal);
        assert_eq!(priced.tax_total, Decimal::ZERO);
    }

    #[test]
    fn refuses_a_tax_rate_and_an_unusable_account() {
        let account = Uuid::now_v7();
        let mut taxed = line(Some(account), 1, "1");
        taxed.tax_rate_id = Some("tax-1".to_string());
        let accounts = HashMap::from([(account, false)]);
        let none = HashMap::new();
        assert_eq!(
            price_lines(
                vec![taxed],
                LineSide::Sales,
                &none,
                &accounts,
                &HashMap::new()
            )
            .unwrap_err(),
            LineError::UnknownTaxRate
        );
        assert_eq!(
            price_lines(
                vec![line(Some(account), 1, "1")],
                LineSide::Purchase,
                &none,
                &accounts,
                &HashMap::new()
            )
            .unwrap_err(),
            LineError::UnknownAccount(LineSide::Purchase)
        );
        assert_eq!(
            price_lines(
                vec![line(None, 1, "1")],
                LineSide::Sales,
                &none,
                &accounts,
                &HashMap::new()
            )
            .unwrap_err(),
            LineError::UnknownAccount(LineSide::Sales)
        );
    }
}
