//! Who owes whom: balances from expenses and transfers, and the payments that settle them.
//! The rules are pure functions on plain numbers (Rappen), so they're easy to test; the
//! app computes the balances in the database (`household_balances`) by the same rule.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use laravel::db;
use serde::Serialize;

/// One expense or transfer: who paid how much, and each participant's part.
pub struct Entry {
    pub paid_by: i64,
    pub amount: i64,
    pub parts: Vec<(i64, i64)>,
}

/// A suggested payment that settles balances.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Settlement {
    pub from: i64,
    pub to: i64,
    /// In Rappen.
    pub amount: i64,
}

/// Balance per user: what they paid minus their parts. Positive means the others
/// owe them, negative that they owe. Always sums to zero, because every entry's
/// parts add up to its amount. Users without entries are missing (balance 0).
pub fn balances(entries: &[Entry]) -> BTreeMap<i64, i64> {
    let mut balances = BTreeMap::new();

    for entry in entries {
        *balances.entry(entry.paid_by).or_insert(0) += entry.amount;
        for (user, part) in &entry.parts {
            *balances.entry(*user).or_insert(0) -= part;
        }
    }

    balances
}

#[derive(db::FromRow)]
struct BalanceRow {
    user_id: i64,
    balance: i64,
}

/// The balances of a household, computed by the database over all its expenses and
/// transfers (the same rule as `balances`): no need to load the whole history.
pub async fn household_balances(household_id: i64) -> laravel::Result<BTreeMap<i64, i64>> {
    let rows = db::query!(
        "SELECT user_id, SUM(amount)::bigint AS balance
         FROM (
             SELECT paid_by AS user_id, amount
             FROM expenses
             WHERE household_id = {household_id}
             UNION ALL
             SELECT expense_parts.user_id, -expense_parts.amount
             FROM expense_parts
             JOIN expenses ON expenses.id = expense_parts.expense_id
             WHERE expenses.household_id = {household_id}
         ) AS entries
         GROUP BY user_id"
    )
    .select_as::<BalanceRow>()
    .await?;

    Ok(rows.into_iter().map(|row| (row.user_id, row.balance)).collect())
}

/// Payments that bring every balance to zero: the largest debtor pays the largest
/// creditor, as much as possible, until nothing is left. Exact for two people,
/// at most n−1 payments in general (not always the fewest possible, which is NP-hard).
/// Ties go by user id, so the same balances always give the same suggestions.
pub fn settle(balances: &BTreeMap<i64, i64>) -> Vec<Settlement> {
    let mut debtors: Vec<(i64, i64)> = balances
        .iter()
        .filter(|(_, balance)| **balance < 0)
        .map(|(user, balance)| (*user, -balance))
        .collect();
    let mut creditors: Vec<(i64, i64)> = balances
        .iter()
        .filter(|(_, balance)| **balance > 0)
        .map(|(user, balance)| (*user, *balance))
        .collect();

    let mut settlements = Vec::new();
    loop {
        // Largest first; the stable sort keeps the id order for ties.
        debtors.sort_by_key(|&(_, rest)| Reverse(rest));
        creditors.sort_by_key(|&(_, rest)| Reverse(rest));

        let (Some(debtor), Some(creditor)) = (debtors.first_mut(), creditors.first_mut()) else {
            break;
        };
        if debtor.1 == 0 || creditor.1 == 0 {
            break;
        }

        let amount = debtor.1.min(creditor.1);
        settlements.push(Settlement {
            from: debtor.0,
            to: creditor.0,
            amount,
        });
        debtor.1 -= amount;
        creditor.1 -= amount;

        debtors.retain(|(_, rest)| *rest > 0);
        creditors.retain(|(_, rest)| *rest > 0);
    }

    settlements
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(paid_by: i64, amount: i64, parts: &[(i64, i64)]) -> Entry {
        Entry {
            paid_by,
            amount,
            parts: parts.to_vec(),
        }
    }

    #[test]
    fn two_people_one_expense() {
        let balances = balances(&[entry(1, 1000, &[(1, 500), (2, 500)])]);
        assert_eq!(balances, BTreeMap::from([(1, 500), (2, -500)]));
        assert_eq!(
            settle(&balances),
            vec![Settlement {
                from: 2,
                to: 1,
                amount: 500
            }]
        );
    }

    #[test]
    fn expenses_in_both_directions_net_out() {
        let balances = balances(&[
            entry(1, 1000, &[(1, 500), (2, 500)]),
            entry(2, 600, &[(1, 300), (2, 300)]),
        ]);
        assert_eq!(
            settle(&balances),
            vec![Settlement {
                from: 2,
                to: 1,
                amount: 200
            }]
        );
    }

    #[test]
    fn a_transfer_settles_everything() {
        // A transfer is paid by the debtor, with the creditor as the only participant.
        let balances = balances(&[entry(1, 1000, &[(1, 500), (2, 500)]), entry(2, 500, &[(1, 500)])]);
        assert!(balances.values().all(|balance| *balance == 0));
        assert!(settle(&balances).is_empty());
    }

    #[test]
    fn a_partial_transfer_leaves_the_rest() {
        let balances = balances(&[entry(1, 1000, &[(1, 500), (2, 500)]), entry(2, 200, &[(1, 200)])]);
        assert_eq!(
            settle(&balances),
            vec![Settlement {
                from: 2,
                to: 1,
                amount: 300
            }]
        );
    }

    #[test]
    fn three_people() {
        // 1 paid 90 and 2 paid 30, each for all three: everyone owes 40 in total.
        let balances = balances(&[
            entry(1, 9000, &[(1, 3000), (2, 3000), (3, 3000)]),
            entry(2, 3000, &[(1, 1000), (2, 1000), (3, 1000)]),
        ]);
        assert_eq!(balances, BTreeMap::from([(1, 5000), (2, -1000), (3, -4000)]));
        assert_eq!(
            settle(&balances),
            vec![
                Settlement {
                    from: 3,
                    to: 1,
                    amount: 4000
                },
                Settlement {
                    from: 2,
                    to: 1,
                    amount: 1000
                },
            ]
        );
    }

    #[test]
    fn settlements_bring_every_balance_to_zero() {
        let balances = balances(&[
            entry(1, 1001, &[(1, 334), (2, 334), (3, 333)]),
            entry(2, 777, &[(3, 777)]),
            entry(4, 50, &[(1, 25), (4, 25)]),
        ]);
        let mut rest = balances.clone();
        for settlement in settle(&balances) {
            *rest.get_mut(&settlement.from).unwrap() += settlement.amount;
            *rest.get_mut(&settlement.to).unwrap() -= settlement.amount;
        }
        assert!(rest.values().all(|balance| *balance == 0), "{rest:?}");
        assert_eq!(balances.values().sum::<i64>(), 0);
    }
}
