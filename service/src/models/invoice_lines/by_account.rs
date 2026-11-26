use sea_orm::prelude::Decimal;
use uuid::Uuid;

/// One amount per account, in the order the lines first use it, leaving out
/// accounts whose amount is not above zero: the revenue or expense side of
/// the monolith's `book`.
#[must_use]
pub fn by_account(lines: impl IntoIterator<Item = (Uuid, Decimal)>) -> Vec<(Uuid, Decimal)> {
    let mut sums: Vec<(Uuid, Decimal)> = Vec::new();
    for (account_id, amount) in lines {
        match sums.iter_mut().find(|(id, _)| *id == account_id) {
            Some((_, sum)) => *sum += amount,
            None => sums.push((account_id, amount)),
        }
    }
    sums.retain(|(_, amount)| *amount > Decimal::ZERO);
    sums
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_per_account_in_first_use_order() {
        let (a, b, c) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
        let d = Decimal::from;
        assert_eq!(
            by_account([(b, d(5)), (a, d(1)), (b, d(2)), (c, d(0))]),
            vec![(b, d(7)), (a, d(1))]
        );
    }
}
